use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard, PoisonError};

use gr_parser_api::Room;
use r2d2::{Pool, PooledConnection};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::Connection;

use gr_core::TournamentSummary;

use crate::backfill::{self, BackfillReport};
use crate::backup::{self, BackupInfo, BackupKind, DEFAULT_BACKUP_RETENTION};
use crate::error::StoreError;
use crate::hero::{self, HeroProfileRow};
use crate::import_log::{
    self, ImportErrorCount, ImportErrorGroup, ImportErrorRow, ImportFileProgress, NewImportError,
};
use crate::migrate::{self, run_migrations};
use crate::replay::{self, HandReplay};
use crate::repo::{self, HandInsert, ImportReport};
use crate::sessions;
use crate::status;
use crate::summary_repo::{self, AttachSummaryReport};
use crate::tags::{self, TagRow};
use crate::ticket_types::{self, TicketTypeRow};

/// Nom du fichier de base dans le dossier de donnees.
pub const DB_FILE_NAME: &str = "graphite.db";

/// Cle `settings` de la retention des sauvegardes (M8-2, 8 par defaut).
const BACKUP_RETENTION_SETTING_KEY: &str = "backup_retention";

/// Point d'entree du stockage SQLite (ADR-001) : un seul writer proteges par
/// un mutex, un pool de connexions en lecture. Les `PRAGMA` de la PRD §15
/// (`WAL`/`foreign_keys`/`synchronous`) sont appliques a chaque connexion ouverte.
pub struct Store {
    writer: Mutex<Connection>,
    readers: Pool<SqliteConnectionManager>,
    data_dir: PathBuf,
}

impl Store {
    /// Ouvre (ou cree) la base dans `data_dir`, applique les `PRAGMA` puis les
    /// migrations en attente (M2-1).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si `data_dir` ne peut pas etre cree, si la
    /// connexion SQLite echoue, ou si une migration deja appliquee a ete
    /// modifiee depuis (R-SCHEMA).
    pub fn open(data_dir: &Path) -> Result<Self, StoreError> {
        std::fs::create_dir_all(data_dir).map_err(|source| StoreError::CreateDataDir {
            path: data_dir.to_path_buf(),
            source,
        })?;
        let db_path = data_dir.join(DB_FILE_NAME);

        let mut writer = Connection::open(&db_path)?;
        apply_pragmas(&writer)?;
        // M8-2 (PRD §17.2) : sauvegarde supplementaire avant chaque migration.
        if migrate::existing_database_needs_migration(&writer)? {
            backup::backup_connection(
                &writer,
                &backup::backups_dir(data_dir),
                now_ms(),
                BackupKind::PreMigration,
                retention_from(&writer),
            )?;
        }
        run_migrations(&mut writer)?;

        let manager = SqliteConnectionManager::file(&db_path).with_init(|conn| apply_pragmas(conn));
        let readers = Pool::builder().build(manager)?;

        Ok(Self {
            writer: Mutex::new(writer),
            readers,
            data_dir: data_dir.to_path_buf(),
        })
    }

    /// Dossier de donnees de cette base (ADR-007).
    #[must_use]
    pub fn data_dir(&self) -> &Path {
        &self.data_dir
    }

    /// Taille sur disque de la base (fichier principal + journal WAL), en
    /// octets (M8-1, Parametres › Maintenance).
    #[must_use]
    pub fn database_size_bytes(&self) -> u64 {
        ["", "-wal"]
            .iter()
            .filter_map(|suffix| {
                std::fs::metadata(self.data_dir.join(format!("{DB_FILE_NAME}{suffix}"))).ok()
            })
            .map(|m| m.len())
            .sum()
    }

    /// Compacte la base (`VACUUM`, M8-1) puis vide le journal WAL dans le
    /// fichier principal. Tient le mutex du writer pendant l'operation (les
    /// imports attendent) ; a lancer a la demande uniquement.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si SQLite refuse l'operation (ex. base
    /// occupee par une lecture longue).
    pub fn vacuum(&self) -> Result<(), StoreError> {
        self.writer()
            .execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }

    /// Sauvegarde la base maintenant (M8-2) : copie en ligne depuis une
    /// connexion de lecture (n'attend pas le mutex du writer), verification,
    /// compression, retention.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la sauvegarde echoue.
    pub fn backup_now(&self, kind: BackupKind) -> Result<BackupInfo, StoreError> {
        let reader = self.reader()?;
        let retention = retention_from(&reader);
        backup::backup_connection(
            &reader,
            &backup::backups_dir(&self.data_dir),
            now_ms(),
            kind,
            retention,
        )
    }

    /// Sauvegardes presentes, la plus recente d'abord (M8-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si le dossier des sauvegardes est illisible.
    pub fn list_backups(&self) -> Result<Vec<BackupInfo>, StoreError> {
        backup::list_backups(&backup::backups_dir(&self.data_dir))
    }

    /// Programme la restauration de `file_name` au prochain demarrage (M8-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la sauvegarde est introuvable ou si le
    /// marqueur ne peut pas etre ecrit.
    pub fn request_restore(&self, file_name: &str) -> Result<(), StoreError> {
        backup::request_restore(&self.data_dir, file_name)
    }

    /// Acces exclusif a la connexion d'ecriture (ADR-001 : un seul writer).
    pub fn writer(&self) -> MutexGuard<'_, Connection> {
        // Un mutex empoisonne signale un panic ailleurs, deja interdit par
        // R-NOPANIC : recuperer la garde reste le choix le plus sur ici.
        self.writer.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Emprunte une connexion en lecture depuis le pool.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si le pool ne peut fournir aucune connexion
    /// (base verrouillee, pool epuise, connexion invalide).
    pub fn reader(&self) -> Result<PooledConnection<SqliteConnectionManager>, StoreError> {
        Ok(self.readers.get()?)
    }

    /// Insere des mains deja parsees (M2-2), par lots transactionnels de
    /// [`repo::BATCH_SIZE`]. Voir [`repo::insert_hands`] pour le detail
    /// (deduplication, tournois provisoires, `hand_raw` compresse).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si une ecriture SQLite ou la compression du
    /// texte brut echoue.
    pub fn insert_hands(
        &self,
        room: Room,
        hands: &[HandInsert<'_>],
    ) -> Result<ImportReport, StoreError> {
        let mut writer = self.writer();
        repo::insert_hands(&mut writer, room, hands)
    }

    /// Enregistre (ou rafraichit) le fichier importe par son chemin (M2-5).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn upsert_import_file(
        &self,
        path: &str,
        kind: &str,
        size: i64,
        mtime: i64,
        updated_at: i64,
    ) -> Result<i64, StoreError> {
        import_log::upsert_import_file(&self.writer(), path, kind, size, mtime, updated_at)
    }

    /// Consigne une erreur d'import isolee (M2-5, onglet Erreurs d'import).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn record_import_error(&self, error: &NewImportError<'_>) -> Result<i64, StoreError> {
        import_log::record_import_error(&self.writer(), error)
    }

    /// Liste les erreurs d'import, la plus recente d'abord (M2-5).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_import_errors(
        &self,
        status: Option<&str>,
    ) -> Result<Vec<ImportErrorRow>, StoreError> {
        let reader = self.reader()?;
        import_log::list_import_errors(&reader, status)
    }

    /// Recupere une erreur d'import par id (M2-5, action Reparser/Copier).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn get_import_error(&self, id: i64) -> Result<Option<ImportErrorRow>, StoreError> {
        let reader = self.reader()?;
        import_log::get_import_error(&reader, id)
    }

    /// Ids des erreurs d'import ouvertes enregistrees par une autre version du
    /// parser que `current_version`, apres `after_id`, au plus `limit` (M9-0).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_stale_open_import_error_ids(
        &self,
        current_version: &str,
        after_id: i64,
        limit: usize,
    ) -> Result<Vec<i64>, StoreError> {
        let reader = self.reader()?;
        import_log::list_stale_open_import_error_ids(&reader, current_version, after_id, limit)
    }

    /// Nombre d'erreurs d'import par code et par statut (M9-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn count_import_errors(&self) -> Result<Vec<ImportErrorCount>, StoreError> {
        let reader = self.reader()?;
        import_log::count_import_errors(&reader)
    }

    /// Groupes d'erreurs d'import par fichier puis par code (M9-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_import_error_groups(
        &self,
        status: Option<&str>,
    ) -> Result<Vec<ImportErrorGroup>, StoreError> {
        let reader = self.reader()?;
        import_log::list_import_error_groups(&reader, status)
    }

    /// Une page des erreurs d'un groupe (fichier, code), par ordre d'id (M9-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_import_errors_in_group(
        &self,
        file_id: i64,
        code: &str,
        status: Option<&str>,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<ImportErrorRow>, StoreError> {
        let reader = self.reader()?;
        import_log::list_import_errors_in_group(&reader, file_id, code, status, offset, limit)
    }

    /// Ids des erreurs ouvertes d'un groupe (M9-2, "Reparser le groupe").
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_open_import_error_ids_in_group(
        &self,
        file_id: i64,
        code: &str,
    ) -> Result<Vec<i64>, StoreError> {
        let reader = self.reader()?;
        import_log::list_open_import_error_ids_in_group(&reader, file_id, code)
    }

    /// Ignore toutes les erreurs ouvertes d'un groupe (M9-2). Renvoie leur nombre.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn ignore_import_error_group(&self, file_id: i64, code: &str) -> Result<usize, StoreError> {
        import_log::ignore_import_error_group(&self.writer(), file_id, code)
    }

    /// Debut du texte brut des erreurs ouvertes apres `after_id` (M9-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_open_import_error_headers(
        &self,
        after_id: i64,
        limit: usize,
    ) -> Result<Vec<(i64, String)>, StoreError> {
        let reader = self.reader()?;
        import_log::list_open_import_error_headers(&reader, after_id, limit)
    }

    /// Change le statut de plusieurs erreurs d'import en une transaction (M9-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn set_import_errors_status(&self, ids: &[i64], status: &str) -> Result<(), StoreError> {
        import_log::set_import_errors_status(&mut self.writer(), ids, status)
    }

    /// Change le statut d'une erreur d'import (M2-5, action Ignorer/Reparser).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn set_import_error_status(&self, id: i64, status: &str) -> Result<(), StoreError> {
        import_log::set_import_error_status(&self.writer(), id, status)
    }

    /// Taille et date de modification enregistrees pour un fichier deja
    /// traite de type `kind` (`"HANDS"`/`"SUMMARY"`) ; `None` si jamais vu
    /// sous ce type (M8-12).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn get_import_file_signature(
        &self,
        path: &str,
        kind: &str,
    ) -> Result<Option<(i64, i64)>, StoreError> {
        let reader = self.reader()?;
        import_log::get_import_file_signature(&reader, path, kind)
    }

    /// Lit le progres de lecture connu d'un fichier de mains (M3-2, lecture
    /// incrementale) ; `None` si le fichier n'a jamais ete vu.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn get_import_file_progress(
        &self,
        path: &str,
    ) -> Result<Option<ImportFileProgress>, StoreError> {
        let reader = self.reader()?;
        import_log::get_import_file_progress(&reader, path)
    }

    /// Avance `last_offset`/`size` d'un fichier apres une lecture
    /// incrementale reussie (M3-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn update_import_file_progress(
        &self,
        file_id: i64,
        size: i64,
        last_offset: i64,
        updated_at: i64,
    ) -> Result<(), StoreError> {
        import_log::update_import_file_progress(
            &self.writer(),
            file_id,
            size,
            last_offset,
            updated_at,
        )
    }

    /// Chemins actuellement suivis comme fichiers de mains presents (M3-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_tracked_hand_file_paths(&self) -> Result<Vec<String>, StoreError> {
        let reader = self.reader()?;
        import_log::list_tracked_hand_file_paths(&reader)
    }

    /// Marque un fichier de mains comme introuvable (renomme/supprime,
    /// M3-2) ; les mains deja importees restent en base.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn mark_import_file_missing(&self, path: &str, updated_at: i64) -> Result<(), StoreError> {
        import_log::mark_import_file_missing(&self.writer(), path, updated_at)
    }

    /// Met a jour une erreur d'import apres un reparse toujours infructueux
    /// (M2-5) : le statut reste `OPEN`.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn update_import_error_failure(
        &self,
        id: i64,
        code: &str,
        message: &str,
        parser_version: &str,
    ) -> Result<(), StoreError> {
        import_log::update_import_error_failure(&self.writer(), id, code, message, parser_version)
    }

    /// Date une erreur d'import de la version du parser qui l'a retentee
    /// (M9-0), sans changer son code, son message ni son statut.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn update_import_error_version(
        &self,
        id: i64,
        parser_version: &str,
    ) -> Result<(), StoreError> {
        import_log::update_import_error_version(&self.writer(), id, parser_version)
    }

    /// Rattache un summary deja parse a son tournoi (M2-6, PRD §8.5) : cree
    /// le tournoi "provisoire" au besoin, met a jour le buy-in exact et le
    /// statut (`COMPLETE`), ecrit `tournament_entries`/`tournament_bullets`.
    /// Fonctionne quel que soit l'ordre d'import par rapport aux mains.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn attach_summary(
        &self,
        room: Room,
        summary: &TournamentSummary,
    ) -> Result<AttachSummaryReport, StoreError> {
        let mut writer = self.writer();
        summary_repo::attach_summary(&mut writer, room, summary)
    }

    /// Marque `INCOMPLETE` tout tournoi encore `PROVISIONAL` dont la
    /// derniere main connue remonte a plus de `stale_after_hours` heures
    /// avant `now_ms` (M2-6, PRD §8.5). Renvoie le nombre de tournois marques.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn mark_stale_provisional_tournaments_incomplete(
        &self,
        now_ms: i64,
        stale_after_hours: i64,
    ) -> Result<usize, StoreError> {
        let writer = self.writer();
        summary_repo::mark_stale_provisional_tournaments_incomplete(
            &writer,
            now_ms,
            stale_after_hours,
        )
    }

    /// Calcule `net_chips`/`net_bb` pour les mains importees avant M6-3
    /// (colonnes prevues depuis M2-1, jamais calculees jusqu'ici). Par lots,
    /// sans tenir le mutex du writer pendant les calculs (M8-0) ; sans effet
    /// une fois une passe complete terminee.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn backfill_net_chips(&self) -> Result<BackfillReport, StoreError> {
        backfill::backfill_net_chips(self)
    }

    /// Calcule `hand_players.hand_class` (PRD §13.5, grille 13×13) pour les
    /// mains Hero importees avant M7-7 (colonne prevue depuis M2-1, jamais
    /// calculee jusqu'ici). Par lots, sans tenir le mutex du writer pendant
    /// les calculs (M8-0) ; sans effet une fois une passe complete terminee.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn backfill_hand_class(&self) -> Result<BackfillReport, StoreError> {
        backfill::backfill_hand_class(self)
    }

    /// Calcule position/profondeur/flags preflop-postflop/EV all-in (PRD
    /// §10.2/§10.3/§10.4/§10.6, M4-3/M4-4/M5-4) pour les mains importees
    /// avant que ces stories ne cablent ce calcul (trouve le 30/09 : mains
    /// reelles importees le 28/09, avant M4-3/M4-4 le 29/09). Par lots,
    /// sans tenir le mutex du writer pendant les calculs (M8-0) ; sans effet
    /// une fois une passe complete terminee.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn backfill_seat_stats(&self) -> Result<BackfillReport, StoreError> {
        backfill::backfill_seat_stats(self)
    }

    /// Recalcule une fois les stats de siege de toutes les mains (M4-8 :
    /// correctif de `gr-stats` sur les lignes `collected` preflop). Par lots,
    /// comme les rattrapages ; sans effet une fois la passe terminee.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si une lecture ou une ecriture SQLite echoue.
    pub fn recompute_seat_stats_after_m4_8(&self) -> Result<BackfillReport, StoreError> {
        backfill::recompute_seat_stats_after_m4_8(self)
    }

    /// Recalcule une fois les stats de siege de toutes les mains (M9-3 :
    /// positions ancrees sur les blindes postees, CO a 4 joueurs). Par lots ;
    /// sans effet une fois la passe terminee.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si une lecture ou une ecriture SQLite echoue.
    pub fn recompute_seat_stats_after_m9_3(&self) -> Result<BackfillReport, StoreError> {
        backfill::recompute_seat_stats_after_m9_3(self)
    }

    /// Cree un profil Hero (M3-1/M3-5, D19). Si `is_default` est vrai, les
    /// autres profils existants sont retrogrades.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue (ex. nom deja pris).
    pub fn create_hero_profile(&self, name: &str, is_default: bool) -> Result<i64, StoreError> {
        let writer = self.writer();
        hero::create_hero_profile(&writer, name, is_default)
    }

    /// Rattache le pseudo `screen_name` (cree s'il est inconnu) au profil
    /// `profile_id` (M3-1/M3-5).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn link_hero_account(
        &self,
        profile_id: i64,
        room: Room,
        screen_name: &str,
    ) -> Result<(), StoreError> {
        let writer = self.writer();
        hero::link_hero_account(&writer, profile_id, room, screen_name)
    }

    /// Liste tous les profils Hero, le profil par defaut d'abord.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_hero_profiles(&self) -> Result<Vec<HeroProfileRow>, StoreError> {
        let reader = self.reader()?;
        hero::list_hero_profiles(&reader)
    }

    /// Detache un pseudo d'un profil Hero (M3-5). Sans effet si non rattache.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn unlink_hero_account(
        &self,
        profile_id: i64,
        room: Room,
        screen_name: &str,
    ) -> Result<(), StoreError> {
        let writer = self.writer();
        hero::unlink_hero_account(&writer, profile_id, room, screen_name)
    }

    /// Renomme un profil Hero (M3-5).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn rename_hero_profile(&self, profile_id: i64, new_name: &str) -> Result<(), StoreError> {
        let writer = self.writer();
        hero::rename_hero_profile(&writer, profile_id, new_name)
    }

    /// Pseudos actuellement rattaches a un profil Hero (M3-5).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_hero_account_pseudos(&self, profile_id: i64) -> Result<Vec<String>, StoreError> {
        let reader = self.reader()?;
        hero::list_hero_account_pseudos(&reader, profile_id)
    }

    /// Lit une valeur de `settings` (M3-1 : flag "premier lancement termine").
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn get_setting(&self, key: &str) -> Result<Option<String>, StoreError> {
        let reader = self.reader()?;
        hero::get_setting(&reader, key)
    }

    /// Ecrit (ou remplace) une valeur de `settings`.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn set_setting(&self, key: &str, value_json: &str) -> Result<(), StoreError> {
        let writer = self.writer();
        hero::set_setting(&writer, key, value_json)
    }

    /// Nombre de mains du profil Hero `profile_id` jouees depuis `since_ms`
    /// (epoch ms UTC), pour la barre d'etat "Mains aujourd'hui" (M3-3,
    /// scopee par profil depuis M3-5).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn count_hero_hands_since(
        &self,
        profile_id: i64,
        since_ms: i64,
    ) -> Result<i64, StoreError> {
        let reader = self.reader()?;
        status::count_hero_hands_since(&reader, profile_id, since_ms)
    }

    /// Nombre total de mains importees, tous profils/salles confondus (PRD
    /// §13.1, ecran Accueil M6-2, carte "etat de l'import").
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn count_all_hands(&self) -> Result<i64, StoreError> {
        let reader = self.reader()?;
        status::count_all_hands(&reader)
    }

    /// Horodatage de la derniere main jouee par le profil Hero `profile_id`,
    /// pour la barre d'etat "Derniere main" (M3-3, scopee par profil depuis
    /// M3-5). `None` si aucune main de ce profil n'est encore en base.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn latest_hero_hand_played_at(&self, profile_id: i64) -> Result<Option<i64>, StoreError> {
        let reader = self.reader()?;
        status::latest_hero_hand_played_at(&reader, profile_id)
    }

    /// Regroupe les mains d'Hero en sessions (M3-4, PRD §9.3/H3), avec un
    /// seuil configurable (`settings.session_gap_minutes`, 30 par defaut).
    /// Recalcul integral a chaque appel : correct quelle que soit l'ordre
    /// d'arrivee des mains (import hors ordre, reparse). Renvoie le nombre
    /// de sessions creees ; `0` si aucun profil Hero n'existe encore.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn recompute_hero_sessions(&self) -> Result<usize, StoreError> {
        let mut writer = self.writer();
        sessions::recompute_hero_sessions(&mut writer)
    }

    /// La derniere session du profil Hero `profile_id` (PRD §13.1, ecran
    /// Accueil M6-2), avec les tournois qu'elle a touches. `None` si ce
    /// profil n'a encore aucune session (aucune main importee).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn latest_session(
        &self,
        profile_id: i64,
    ) -> Result<Option<crate::LastSessionRow>, StoreError> {
        let reader = self.reader()?;
        sessions::latest_session(&reader, profile_id)
    }

    /// Somme des durees de session du profil Hero `profile_id` dont
    /// `started_at` tombe dans `[since_ms, until_ms)` (PRD §13.1, KPI "$/h",
    /// M6-2). Voir [`sessions::total_session_ms_in_range`] pour
    /// l'approximation documentee.
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn total_session_ms_in_range(
        &self,
        profile_id: i64,
        since_ms: Option<i64>,
        until_ms: Option<i64>,
    ) -> Result<i64, StoreError> {
        let reader = self.reader()?;
        sessions::total_session_ms_in_range(&reader, profile_id, since_ms, until_ms)
    }

    /// Crée un type de ticket, ou met à jour sa valeur faciale s'il existe
    /// déjà (M5-2, PRD §8.6).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'écriture ou la lecture SQLite échoue.
    pub fn create_or_update_ticket_type(
        &self,
        room: Room,
        label: &str,
        face_value_cents: Option<i64>,
    ) -> Result<i64, StoreError> {
        let writer = self.writer();
        let room_id = repo::get_or_create_room(&writer, room)?;
        ticket_types::create_or_update_ticket_type(&writer, room_id, label, face_value_cents)
    }

    /// Liste les types de tickets connus pour `room` (M5-2).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite échoue.
    pub fn list_ticket_types(&self, room: Room) -> Result<Vec<TicketTypeRow>, StoreError> {
        let reader = self.reader()?;
        let room_id = repo::get_or_create_room(&reader, room)?;
        ticket_types::list_ticket_types(&reader, room_id)
    }

    /// Marque (ou démarque, avec `ticket_type_id: None`) le tournoi
    /// `tournament_id` comme payé avec un ticket par `player_id` (M5-2,
    /// PRD §8.6, édition de métadonnée).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'écriture SQLite échoue.
    pub fn set_tournament_entry_ticket_used(
        &self,
        tournament_id: i64,
        player_id: i64,
        ticket_type_id: Option<i64>,
    ) -> Result<(), StoreError> {
        let writer = self.writer();
        ticket_types::set_tournament_entry_ticket_used(
            &writer,
            tournament_id,
            player_id,
            ticket_type_id,
        )
    }

    /// Enregistre (ou efface, avec `ticket_type_id: None`) le ticket gagné
    /// par `player_id` au tournoi `tournament_id` (M5-2, PRD §8.6).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'écriture SQLite échoue.
    pub fn set_tournament_entry_ticket_won(
        &self,
        tournament_id: i64,
        player_id: i64,
        ticket_type_id: Option<i64>,
        count: i64,
    ) -> Result<(), StoreError> {
        let writer = self.writer();
        ticket_types::set_tournament_entry_ticket_won(
            &writer,
            tournament_id,
            player_id,
            ticket_type_id,
            count,
        )
    }

    /// Liste les tags connus (predefinis d'abord, M6-5/M7-4).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn list_tags(&self) -> Result<Vec<TagRow>, StoreError> {
        let reader = self.reader()?;
        tags::list_tags(&reader)
    }

    /// Applique `tag_id` a chaque main de `hand_ids` (M6-5, PRD §13.4 :
    /// "selection multiple -> tag en masse").
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
    pub fn tag_hands(&self, hand_ids: &[i64], tag_id: i64, now_ms: i64) -> Result<(), StoreError> {
        let mut writer = self.writer();
        tags::tag_hands(&mut writer, hand_ids, tag_id, now_ms)
    }

    /// Rejeu pas-a-pas de la main `hand_id` (M7-3, PRD §13.7). `None` si la
    /// main est inconnue ou si son texte brut ne reparse plus (jamais
    /// observe, meme garde que [`Store::backfill_net_chips`]).
    ///
    /// # Errors
    /// Renvoie une [`StoreError`] si la lecture SQLite echoue.
    pub fn get_hand_replay(&self, hand_id: i64) -> Result<Option<HandReplay>, StoreError> {
        let reader = self.reader()?;
        replay::get_hand_replay(&reader, hand_id)
    }
}

fn apply_pragmas(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA foreign_keys = ON;
         PRAGMA synchronous = NORMAL;",
    )
}

/// Retention configuree (`settings.backup_retention`), 8 par defaut ; une
/// valeur absente ou invalide retombe sur le defaut.
fn retention_from(conn: &Connection) -> usize {
    hero::get_setting(conn, BACKUP_RETENTION_SETTING_KEY)
        .ok()
        .flatten()
        .and_then(|v| v.trim_matches('"').parse::<usize>().ok())
        .filter(|n| *n > 0)
        .unwrap_or(DEFAULT_BACKUP_RETENTION)
}

fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_the_database_file_on_first_launch() {
        let dir = tempfile::tempdir().expect("temp dir");
        let db_path = dir.path().join(DB_FILE_NAME);
        assert!(!db_path.exists());

        let store = Store::open(dir.path()).expect("store should open on first launch");
        assert!(db_path.exists());

        let count: i64 = store
            .writer()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'tournaments'",
                [],
                |row| row.get(0),
            )
            .expect("tournaments table should exist after migration");
        assert_eq!(count, 1);
    }

    #[test]
    fn creates_the_data_dir_when_it_does_not_exist_yet() {
        let dir = tempfile::tempdir().expect("temp dir");
        let nested = dir.path().join("nested").join("data");
        assert!(!nested.exists());

        Store::open(&nested).expect("store should create missing parent directories");
        assert!(nested.join(DB_FILE_NAME).exists());
    }

    /// M8-2 (PRD §17.2) : une base existante est sauvegardee avant qu'une
    /// migration en attente ne lui soit appliquee ; une base neuve ou deja a
    /// jour ne l'est pas.
    #[test]
    fn an_existing_database_is_backed_up_before_a_pending_migration() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("first open");
        assert!(
            store.list_backups().expect("list").is_empty(),
            "base neuve : rien a sauvegarder"
        );
        drop(store);

        let store = Store::open(dir.path()).expect("second open");
        assert!(
            store.list_backups().expect("list").is_empty(),
            "base a jour : pas de sauvegarde"
        );
        // Simule une base anterieure a la migration 0005.
        store
            .writer()
            .execute_batch(
                "DROP INDEX ix_hands_hero_player_played_at;
                 DELETE FROM schema_migrations WHERE version = '0005_hands_hero_player_played_at_index';",
            )
            .expect("rewind migration 0005");
        drop(store);

        let store = Store::open(dir.path()).expect("open with a pending migration");
        let backups = store.list_backups().expect("list");
        assert_eq!(backups.len(), 1);
        assert_eq!(backups[0].kind, BackupKind::PreMigration);
    }

    #[test]
    fn vacuum_succeeds_and_the_database_size_is_reported() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("store");
        assert!(store.database_size_bytes() > 0);
        store.vacuum().expect("vacuum should succeed");
        assert!(store.database_size_bytes() > 0);
    }

    #[test]
    fn reopening_an_existing_database_is_a_no_op() {
        let dir = tempfile::tempdir().expect("temp dir");
        Store::open(dir.path()).expect("first open should create and migrate the database");
        Store::open(dir.path()).expect("second open should find an up-to-date schema");
    }

    #[test]
    fn reader_pool_can_read_what_the_writer_committed() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("store should open");

        store
            .writer()
            .execute(
                "INSERT INTO rooms (id, code, name) VALUES (1, 'winamax', 'Winamax')",
                [],
            )
            .expect("insert via the writer connection");

        let reader = store.reader().expect("a pooled reader connection");
        let name: String = reader
            .query_row("SELECT name FROM rooms WHERE id = 1", [], |row| row.get(0))
            .expect("the reader should see the committed row");
        assert_eq!(name, "Winamax");
    }

    #[test]
    fn foreign_keys_are_enforced_on_every_connection() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("store should open");

        let err = store
            .writer()
            .execute(
                "INSERT INTO players (id, room_id, screen_name) VALUES (1, 999, 'Hero')",
                [],
            )
            .expect_err("a missing room_id should violate the foreign key");
        assert!(matches!(
            err,
            rusqlite::Error::SqliteFailure(ref e, _)
                if e.code == rusqlite::ErrorCode::ConstraintViolation
        ));
    }
}
