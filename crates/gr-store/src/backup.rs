//! Sauvegardes et restauration (M8-2, PRD §17.2, D33).
//!
//! - Copie par l'API de backup en ligne SQLite (une seule etape : copie
//!   coherente meme si l'import ecrit en parallele), verification
//!   `PRAGMA integrity_check` sur la copie, puis compression zstd.
//! - Fichiers `backups/graphite-<epoch_ms>-<type>.db.zst` ; retention des N
//!   plus recents (4 par defaut, decision du 16/12), tous types confondus.
//! - Planification mensuelle (decision de Frederic, 16/12) : le 1er du mois
//!   a 12:00 heure de Paris, ou au
//!   premier lancement suivant si l'app etait fermee.
//! - Restauration en deux temps : l'UI demande la restauration (fichier
//!   marqueur), l'app redemarre, et la base est remplacee avant d'etre
//!   rouverte. La base courante est conservee a cote
//!   (`graphite.db.before-restore-<epoch_ms>`).

use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::{Path, PathBuf};
use std::time::Duration;

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, OpenFlags};

use crate::error::StoreError;

/// Retention par defaut (decision de Frederic, 16/12 : 4).
pub const DEFAULT_BACKUP_RETENTION: usize = 4;

const BACKUP_PREFIX: &str = "graphite-";
const BACKUP_SUFFIX: &str = ".db.zst";
const RESTORE_MARKER: &str = "restore.pending";
const ZSTD_LEVEL: i32 = 3;

const HOUR_MS: i64 = 3_600_000;
const DAY_MS: i64 = 24 * HOUR_MS;

/// Origine d'une sauvegarde.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupKind {
    /// Sauvegarde mensuelle automatique.
    Monthly,
    /// « Sauvegarder maintenant » (Parametres).
    Manual,
    /// Avant l'application d'une migration de schema.
    PreMigration,
}

impl BackupKind {
    /// Etiquette stable, utilisee dans le nom de fichier et cote UI.
    #[must_use]
    pub fn tag(self) -> &'static str {
        match self {
            BackupKind::Monthly => "monthly",
            BackupKind::Manual => "manual",
            BackupKind::PreMigration => "premigration",
        }
    }

    fn from_tag(tag: &str) -> Option<Self> {
        match tag {
            // `weekly` : etiquette des premieres builds de M8-2 (16/12),
            // avant le passage au mensuel ; lue comme une sauvegarde planifiee.
            "monthly" | "weekly" => Some(BackupKind::Monthly),
            "manual" => Some(BackupKind::Manual),
            "premigration" => Some(BackupKind::PreMigration),
            _ => None,
        }
    }
}

/// Une sauvegarde presente sur disque.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupInfo {
    pub file_name: String,
    pub path: PathBuf,
    pub created_at_ms: i64,
    pub kind: BackupKind,
    pub size_bytes: u64,
}

/// Dossier des sauvegardes (`<data_dir>/backups`).
#[must_use]
pub fn backups_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("backups")
}

fn io_error(path: &Path) -> impl FnOnce(std::io::Error) -> StoreError + '_ {
    move |source| StoreError::BackupFile {
        path: path.to_path_buf(),
        source,
    }
}

/// Sauvegarde la base ouverte par `source` dans `dir`, verifie la copie,
/// la compresse, puis applique la retention.
///
/// # Errors
/// Renvoie une [`StoreError`] si la copie, la verification, la compression
/// ou l'ecriture du fichier echoue ; aucun fichier partiel n'est laisse.
pub(crate) fn backup_connection(
    source: &Connection,
    dir: &Path,
    now_ms: i64,
    kind: BackupKind,
    retention: usize,
) -> Result<BackupInfo, StoreError> {
    std::fs::create_dir_all(dir).map_err(io_error(dir))?;
    let stem = format!("{BACKUP_PREFIX}{now_ms}-{}", kind.tag());
    let raw_path = dir.join(format!("{stem}.db.tmp"));
    let final_path = dir.join(format!("{stem}{BACKUP_SUFFIX}"));
    let part_path = dir.join(format!("{stem}{BACKUP_SUFFIX}.part"));

    let result = (|| {
        {
            let mut copy = Connection::open(&raw_path)?;
            let backup = Backup::new(source, &mut copy)?;
            // -1 : toutes les pages en une etape, donc sous une seule
            // transaction de lecture (pas de redemarrage si l'import ecrit).
            // `run_to_completion` refuse -1 : boucle explicite, avec quelques
            // reessais courts si la base est momentanement occupee.
            let mut busy_retries = 0;
            loop {
                match backup.step(-1)? {
                    StepResult::Done => break,
                    StepResult::More => {}
                    StepResult::Busy | StepResult::Locked if busy_retries < 100 => {
                        busy_retries += 1;
                        std::thread::sleep(Duration::from_millis(50));
                    }
                    _ => {
                        return Err(StoreError::Sqlite(rusqlite::Error::SqliteFailure(
                            rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
                            Some("sauvegarde : base occupee".to_string()),
                        )))
                    }
                }
            }
            drop(backup);
            // La copie herite du mode WAL de la source : on revient au
            // journal classique pour ne pas laisser de fichiers -wal/-shm.
            copy.execute_batch("PRAGMA journal_mode = DELETE;")?;
        }
        check_integrity(&raw_path)?;
        compress(&raw_path, &part_path)?;
        std::fs::rename(&part_path, &final_path).map_err(io_error(&final_path))?;
        Ok(())
    })();
    for suffix in ["", "-wal", "-shm", "-journal"] {
        let _ = std::fs::remove_file(dir.join(format!("{stem}.db.tmp{suffix}")));
    }
    if let Err(e) = result {
        let _ = std::fs::remove_file(&part_path);
        return Err(e);
    }

    prune_backups(dir, retention)?;
    let size_bytes = std::fs::metadata(&final_path)
        .map_err(io_error(&final_path))?
        .len();
    Ok(BackupInfo {
        file_name: format!("{stem}{BACKUP_SUFFIX}"),
        path: final_path,
        created_at_ms: now_ms,
        kind,
        size_bytes,
    })
}

fn check_integrity(path: &Path) -> Result<(), StoreError> {
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    let result: String = conn.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result == "ok" {
        Ok(())
    } else {
        Err(StoreError::BackupIntegrity {
            path: path.to_path_buf(),
            result,
        })
    }
}

fn compress(from: &Path, to: &Path) -> Result<(), StoreError> {
    let input = File::open(from).map_err(io_error(from))?;
    let output = File::create(to).map_err(io_error(to))?;
    zstd::stream::copy_encode(BufReader::new(input), BufWriter::new(output), ZSTD_LEVEL)
        .map_err(io_error(to))
}

fn decompress(from: &Path, to: &Path) -> Result<(), StoreError> {
    let input = File::open(from).map_err(io_error(from))?;
    let output = File::create(to).map_err(io_error(to))?;
    zstd::stream::copy_decode(BufReader::new(input), BufWriter::new(output)).map_err(io_error(to))
}

fn parse_backup_name(name: &str) -> Option<(i64, BackupKind)> {
    let core = name
        .strip_prefix(BACKUP_PREFIX)?
        .strip_suffix(BACKUP_SUFFIX)?;
    let (ms, tag) = core.split_once('-')?;
    Some((ms.parse().ok()?, BackupKind::from_tag(tag)?))
}

/// Sauvegardes presentes dans `dir`, la plus recente d'abord (dossier absent
/// = liste vide).
///
/// # Errors
/// Renvoie une [`StoreError`] si le dossier existe mais ne peut pas etre lu.
pub fn list_backups(dir: &Path) -> Result<Vec<BackupInfo>, StoreError> {
    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(io_error(dir)(e)),
    };
    let mut backups: Vec<BackupInfo> = entries
        .flatten()
        .filter_map(|entry| {
            let file_name = entry.file_name().to_string_lossy().into_owned();
            let (created_at_ms, kind) = parse_backup_name(&file_name)?;
            let size_bytes = entry.metadata().ok()?.len();
            Some(BackupInfo {
                path: entry.path(),
                file_name,
                created_at_ms,
                kind,
                size_bytes,
            })
        })
        .collect();
    backups.sort_by_key(|b| std::cmp::Reverse(b.created_at_ms));
    Ok(backups)
}

/// Ne garde que les `retention` sauvegardes les plus recentes (au moins 1).
fn prune_backups(dir: &Path, retention: usize) -> Result<(), StoreError> {
    for old in list_backups(dir)?.into_iter().skip(retention.max(1)) {
        std::fs::remove_file(&old.path).map_err(io_error(&old.path))?;
    }
    Ok(())
}

// --- Planification mensuelle (le 1er a 12:00, Europe/Paris) -----------------

/// Jours depuis le 1970-01-01 pour une date civile (algorithme de Howard
/// Hinnant, calendrier gregorien proleptique).
fn days_from_civil(year: i64, month: i64, day: i64) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (month + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// Date civile (annee, mois, jour) d'un nombre de jours depuis le 1970-01-01.
fn civil_from_days(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    (yoe + era * 400 + i64::from(month <= 2), month, day)
}

/// 0 = dimanche (le 1970-01-01 etait un jeudi).
fn weekday(days: i64) -> i64 {
    (days + 4).rem_euclid(7)
}

/// Jour (depuis epoch) du dernier dimanche du mois.
fn last_sunday(year: i64, month: i64) -> i64 {
    let first_of_next = if month == 12 {
        days_from_civil(year + 1, 1, 1)
    } else {
        days_from_civil(year, month + 1, 1)
    };
    let last_day = first_of_next - 1;
    last_day - weekday(last_day)
}

/// Decalage de l'heure de Paris a l'instant `utc_ms` : UTC+2 du dernier
/// dimanche de mars 01:00 UTC au dernier dimanche d'octobre 01:00 UTC,
/// UTC+1 sinon (regle europeenne).
fn paris_offset_ms(utc_ms: i64) -> i64 {
    let (year, _, _) = civil_from_days(utc_ms.div_euclid(DAY_MS));
    let dst_start = last_sunday(year, 3) * DAY_MS + HOUR_MS;
    let dst_end = last_sunday(year, 10) * DAY_MS + HOUR_MS;
    if (dst_start..dst_end).contains(&utc_ms) {
        2 * HOUR_MS
    } else {
        HOUR_MS
    }
}

/// Jour du mois par defaut de la sauvegarde planifiee (le 1er).
pub const DEFAULT_BACKUP_DAY: i64 = 1;
/// Heure par defaut (heure de Paris) de la sauvegarde planifiee (12:00).
pub const DEFAULT_BACKUP_HOUR: i64 = 12;

/// Instant (UTC) du dernier creneau mensuel — le `day` du mois (1 a 28) a
/// `hour`:00 heure de Paris (0 a 23), reglables dans Parametres (M8-1) —
/// anterieur ou egal a `now_ms`. Les valeurs hors bornes sont ramenees dans
/// les bornes.
#[must_use]
pub fn last_monthly_slot_ms(now_ms: i64, day: i64, hour: i64) -> i64 {
    let day = day.clamp(1, 28);
    let hour = hour.clamp(0, 23);
    let local_now = now_ms + paris_offset_ms(now_ms);
    let (year, month, _) = civil_from_days(local_now.div_euclid(DAY_MS));
    let mut slot_local = days_from_civil(year, month, day) * DAY_MS + hour * HOUR_MS;
    if slot_local > local_now {
        let (prev_year, prev_month) = if month == 1 {
            (year - 1, 12)
        } else {
            (year, month - 1)
        };
        slot_local = days_from_civil(prev_year, prev_month, day) * DAY_MS + hour * HOUR_MS;
    }
    // Decalage evalue juste avant l'heure locale du creneau ; seule une
    // heure reglee pendant le changement d'heure (02:00-03:00) peut etre
    // decalee d'une heure, sans consequence pour une sauvegarde mensuelle.
    slot_local - paris_offset_ms(slot_local - HOUR_MS)
}

/// Une sauvegarde mensuelle est-elle due ? Oui si aucune sauvegarde
/// n'existe, ou si la plus recente (tous types) precede le dernier creneau
/// (PRD §17.2 : « ou au premier lancement suivant si l'app etait fermee »).
#[must_use]
pub fn is_monthly_backup_due(
    now_ms: i64,
    latest_backup_ms: Option<i64>,
    day: i64,
    hour: i64,
) -> bool {
    latest_backup_ms.is_none_or(|latest| latest < last_monthly_slot_ms(now_ms, day, hour))
}

// --- Restauration ----------------------------------------------------------

/// Programme la restauration de `file_name` (une sauvegarde de
/// `backups_dir(data_dir)`) au prochain demarrage.
///
/// # Errors
/// [`StoreError::UnknownBackup`] si le nom ne designe pas une sauvegarde
/// existante ; [`StoreError::BackupFile`] si le marqueur ne peut pas etre ecrit.
pub fn request_restore(data_dir: &Path, file_name: &str) -> Result<(), StoreError> {
    let exists = list_backups(&backups_dir(data_dir))?
        .iter()
        .any(|b| b.file_name == file_name);
    if !exists {
        return Err(StoreError::UnknownBackup {
            name: file_name.to_string(),
        });
    }
    let marker = data_dir.join(RESTORE_MARKER);
    std::fs::write(&marker, file_name).map_err(io_error(&marker))
}

/// Applique une restauration programmee, **avant** l'ouverture de la base.
/// Renvoie le chemin ou l'ancienne base a ete conservee, ou `None` si rien
/// n'etait programme. Une sauvegarde introuvable ou corrompue laisse la base
/// courante intacte.
///
/// # Errors
/// Renvoie une [`StoreError`] si la sauvegarde est introuvable, corrompue,
/// ou si les fichiers ne peuvent pas etre deplaces.
pub fn apply_pending_restore(
    data_dir: &Path,
    db_file_name: &str,
    now_ms: i64,
) -> Result<Option<PathBuf>, StoreError> {
    let marker = data_dir.join(RESTORE_MARKER);
    let Ok(file_name) = std::fs::read_to_string(&marker) else {
        return Ok(None);
    };
    // Le marqueur est consomme quoi qu'il arrive : un echec ne doit pas
    // bloquer chaque demarrage.
    let _ = std::fs::remove_file(&marker);
    let file_name = file_name.trim().to_string();
    let backup = list_backups(&backups_dir(data_dir))?
        .into_iter()
        .find(|b| b.file_name == file_name)
        .ok_or(StoreError::UnknownBackup { name: file_name })?;

    let restoring = data_dir.join(format!("{db_file_name}.restoring"));
    let result = decompress(&backup.path, &restoring).and_then(|()| check_integrity(&restoring));
    if let Err(e) = result {
        let _ = std::fs::remove_file(&restoring);
        return Err(e);
    }

    let db_path = data_dir.join(db_file_name);
    let kept = data_dir.join(format!("{db_file_name}.before-restore-{now_ms}"));
    if db_path.exists() {
        std::fs::rename(&db_path, &kept).map_err(io_error(&db_path))?;
    }
    for suffix in ["-wal", "-shm"] {
        let side = data_dir.join(format!("{db_file_name}{suffix}"));
        if side.exists() {
            let kept_side =
                data_dir.join(format!("{db_file_name}.before-restore-{now_ms}{suffix}"));
            std::fs::rename(&side, &kept_side).map_err(io_error(&side))?;
        }
    }
    std::fs::rename(&restoring, &db_path).map_err(io_error(&db_path))?;
    Ok(Some(kept))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_db(path: &Path, rows: i64) -> Connection {
        let conn = Connection::open(path).expect("open sample db");
        conn.execute_batch(
            "PRAGMA journal_mode = WAL; CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT);",
        )
        .expect("schema");
        for i in 0..rows {
            conn.execute("INSERT INTO t (v) VALUES (?1)", [format!("row {i}")])
                .expect("insert");
        }
        conn
    }

    fn count_rows(path: &Path) -> i64 {
        Connection::open(path)
            .expect("open")
            .query_row("SELECT COUNT(*) FROM t", [], |r| r.get(0))
            .expect("count")
    }

    #[test]
    fn a_backup_is_compressed_listed_and_restorable_after_a_restart() {
        let dir = tempfile::tempdir().expect("temp dir");
        let db_path = dir.path().join("graphite.db");
        let conn = sample_db(&db_path, 50);

        let info = backup_connection(
            &conn,
            &backups_dir(dir.path()),
            1_000,
            BackupKind::Manual,
            DEFAULT_BACKUP_RETENTION,
        )
        .expect("backup should succeed");
        assert_eq!(info.file_name, "graphite-1000-manual.db.zst");
        assert_eq!(
            list_backups(&backups_dir(dir.path())).expect("list"),
            vec![info.clone()]
        );

        conn.execute("DELETE FROM t", []).expect("lose data");
        drop(conn);
        assert_eq!(count_rows(&db_path), 0);

        request_restore(dir.path(), &info.file_name).expect("request restore");
        let kept = apply_pending_restore(dir.path(), "graphite.db", 2_000)
            .expect("restore should succeed")
            .expect("a restore was pending");

        assert_eq!(
            count_rows(&db_path),
            50,
            "la base restauree contient les donnees sauvegardees"
        );
        assert!(kept.exists(), "l'ancienne base est conservee");
        assert_eq!(
            apply_pending_restore(dir.path(), "graphite.db", 3_000).expect("no-op"),
            None,
            "le marqueur est consomme"
        );
    }

    #[test]
    fn retention_keeps_only_the_most_recent_backups() {
        let dir = tempfile::tempdir().expect("temp dir");
        let conn = sample_db(&dir.path().join("graphite.db"), 3);
        let backups = backups_dir(dir.path());
        for ms in 1..=5 {
            backup_connection(&conn, &backups, ms * 1_000, BackupKind::Monthly, 3).expect("backup");
        }
        let kept: Vec<i64> = list_backups(&backups)
            .expect("list")
            .iter()
            .map(|b| b.created_at_ms)
            .collect();
        assert_eq!(kept, vec![5_000, 4_000, 3_000]);
    }

    #[test]
    fn restoring_an_unknown_backup_is_refused() {
        let dir = tempfile::tempdir().expect("temp dir");
        assert!(matches!(
            request_restore(dir.path(), "graphite-1-manual.db.zst"),
            Err(StoreError::UnknownBackup { .. })
        ));
    }

    #[test]
    fn a_corrupted_backup_leaves_the_current_database_untouched() {
        let dir = tempfile::tempdir().expect("temp dir");
        let db_path = dir.path().join("graphite.db");
        drop(sample_db(&db_path, 10));
        let backups = backups_dir(dir.path());
        std::fs::create_dir_all(&backups).expect("dir");
        let bogus = zstd::encode_all(&b"not a sqlite database"[..], 3).expect("encode");
        std::fs::write(backups.join("graphite-5-manual.db.zst"), bogus).expect("write");

        request_restore(dir.path(), "graphite-5-manual.db.zst").expect("request");
        assert!(apply_pending_restore(dir.path(), "graphite.db", 9).is_err());
        assert_eq!(count_rows(&db_path), 10);
    }

    fn utc(year: i64, month: i64, day: i64, hour: i64) -> i64 {
        days_from_civil(year, month, day) * DAY_MS + hour * HOUR_MS
    }

    #[test]
    fn the_monthly_slot_is_the_first_at_noon_paris_time_across_dst() {
        // Hiver (UTC+1) : 01/12/2026 12:00 Paris = 11:00 UTC.
        assert_eq!(
            last_monthly_slot_ms(utc(2026, 12, 16, 9), 1, 12),
            utc(2026, 12, 1, 11)
        );
        // Ete (UTC+2) : 01/07/2026 12:00 Paris = 10:00 UTC.
        assert_eq!(
            last_monthly_slot_ms(utc(2026, 7, 8, 0), 1, 12),
            utc(2026, 7, 1, 10)
        );
        // Le 1er avant midi : creneau du mois precedent.
        assert_eq!(
            last_monthly_slot_ms(utc(2026, 12, 1, 10), 1, 12),
            utc(2026, 11, 1, 11)
        );
        // Changement d'annee.
        assert_eq!(
            last_monthly_slot_ms(utc(2027, 1, 1, 8), 1, 12),
            utc(2026, 12, 1, 11)
        );
        // Avril est en heure d'ete (changement le 29/03/2026).
        assert_eq!(
            last_monthly_slot_ms(utc(2026, 4, 2, 0), 1, 12),
            utc(2026, 4, 1, 10)
        );
    }

    #[test]
    fn the_monthly_slot_follows_the_configured_day_and_hour() {
        // Le 15 a 20:00 Paris (hiver, UTC+1) = 19:00 UTC.
        assert_eq!(
            last_monthly_slot_ms(utc(2026, 12, 16, 9), 15, 20),
            utc(2026, 12, 15, 19)
        );
        // Avant le creneau du mois courant : celui du mois precedent.
        assert_eq!(
            last_monthly_slot_ms(utc(2026, 12, 10, 9), 15, 20),
            utc(2026, 11, 15, 19)
        );
        // Jour hors bornes ramene a 28.
        assert_eq!(
            last_monthly_slot_ms(utc(2027, 3, 1, 0), 31, 12),
            utc(2027, 2, 28, 11)
        );
    }

    #[test]
    fn a_monthly_backup_is_due_when_none_exists_or_the_latest_precedes_the_slot() {
        let now = utc(2026, 12, 16, 9);
        let slot = utc(2026, 12, 1, 11);
        assert!(is_monthly_backup_due(now, None, 1, 12));
        assert!(is_monthly_backup_due(now, Some(slot - 1), 1, 12));
        assert!(!is_monthly_backup_due(now, Some(slot), 1, 12));
        assert!(!is_monthly_backup_due(now, Some(now), 1, 12));
    }

    #[test]
    fn a_backup_leaves_no_temporary_files_and_legacy_weekly_names_are_listed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let conn = sample_db(&dir.path().join("graphite.db"), 3);
        let backups = backups_dir(dir.path());
        backup_connection(&conn, &backups, 7_000, BackupKind::Manual, 4).expect("backup");
        std::fs::copy(
            backups.join("graphite-7000-manual.db.zst"),
            backups.join("graphite-6000-weekly.db.zst"),
        )
        .expect("legacy copy");

        let names: Vec<String> = std::fs::read_dir(&backups)
            .expect("read dir")
            .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
            .collect();
        assert!(
            names.iter().all(|n| n.ends_with(".db.zst")),
            "fichiers : {names:?}"
        );
        let listed = list_backups(&backups).expect("list");
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[1].kind, BackupKind::Monthly);
    }
}
