//! Suivi des fichiers importes et des erreurs de parsing (M2-5, PRD §13.10,
//! ecran Logs / onglet Erreurs d'import).

use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::error::StoreError;

/// Enregistre (ou met a jour) le fichier importe par son chemin, unique
/// (PRD §15 `import_files.path UNIQUE`). Renvoie son id.
pub(crate) fn upsert_import_file(
    conn: &Connection,
    path: &str,
    kind: &str,
    size: i64,
    mtime: i64,
    updated_at: i64,
) -> Result<i64, StoreError> {
    conn.execute(
        "INSERT INTO import_files (path, kind, size, mtime, status, updated_at)
         VALUES (?1, ?2, ?3, ?4, 'OK', ?5)
         ON CONFLICT(path) DO UPDATE SET
            size = excluded.size,
            mtime = excluded.mtime,
            status = excluded.status,
            updated_at = excluded.updated_at",
        params![path, kind, size, mtime, updated_at],
    )?;
    Ok(conn.query_row(
        "SELECT id FROM import_files WHERE path = ?1",
        [path],
        |row| row.get(0),
    )?)
}

/// Taille et date de modification enregistrees pour `path` lors de son
/// dernier traitement, si son type (`kind`) correspond (M8-12 : le watcher
/// ne rattache un summary que s'il est nouveau ou a change depuis).
///
/// # Errors
/// Renvoie une [`StoreError`] si la lecture SQLite echoue.
pub(crate) fn get_import_file_signature(
    conn: &Connection,
    path: &str,
    kind: &str,
) -> Result<Option<(i64, i64)>, StoreError> {
    conn.query_row(
        "SELECT size, mtime FROM import_files WHERE path = ?1 AND kind = ?2",
        params![path, kind],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
    .map_err(StoreError::from)
}

/// Etat de suivi d'un fichier de mains deja connu (M3-2, lecture incrementale).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ImportFileProgress {
    pub file_id: i64,
    pub last_offset: i64,
}

/// Lit le progres de lecture connu pour `path` (`None` si jamais vu :
/// l'appelant part alors d'un offset 0).
///
/// # Errors
/// Renvoie une [`StoreError`] si la lecture SQLite echoue.
pub(crate) fn get_import_file_progress(
    conn: &Connection,
    path: &str,
) -> Result<Option<ImportFileProgress>, StoreError> {
    conn.query_row(
        "SELECT id, last_offset FROM import_files WHERE path = ?1",
        [path],
        |row| {
            Ok(ImportFileProgress {
                file_id: row.get(0)?,
                last_offset: row.get(1)?,
            })
        },
    )
    .optional()
    .map_err(StoreError::from)
}

/// Avance `last_offset`/`size` d'un fichier apres une lecture incrementale
/// reussie (M3-2). Remet `status` a `'OK'` (le fichier vient d'etre lu avec
/// succes, meme s'il avait ete marque `MISSING` auparavant).
///
/// # Errors
/// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
pub(crate) fn update_import_file_progress(
    conn: &Connection,
    file_id: i64,
    size: i64,
    last_offset: i64,
    updated_at: i64,
) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE import_files SET size = ?1, last_offset = ?2, status = 'OK', updated_at = ?3
         WHERE id = ?4",
        params![size, last_offset, updated_at, file_id],
    )?;
    Ok(())
}

/// Chemins actuellement suivis comme fichiers de mains presents (M3-2, sert
/// a detecter les renommages/suppressions par difference avec le scan disque
/// courant).
///
/// # Errors
/// Renvoie une [`StoreError`] si la lecture SQLite echoue.
pub(crate) fn list_tracked_hand_file_paths(conn: &Connection) -> Result<Vec<String>, StoreError> {
    let mut stmt =
        conn.prepare("SELECT path FROM import_files WHERE kind = 'HANDS' AND status = 'OK'")?;
    let rows = stmt.query_map([], |row| row.get(0))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Marque un fichier de mains comme introuvable (renomme ou supprime,
/// PRD §8.4 "Robustesse") : les mains deja importees restent en base,
/// mais le fichier n'est plus relu tant qu'il ne reapparait pas au meme
/// chemin (`upsert_import_file` repasse alors son statut a `'OK'`).
///
/// # Errors
/// Renvoie une [`StoreError`] si l'ecriture SQLite echoue.
pub(crate) fn mark_import_file_missing(
    conn: &Connection,
    path: &str,
    updated_at: i64,
) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE import_files SET status = 'MISSING', updated_at = ?1 WHERE path = ?2",
        params![updated_at, path],
    )?;
    Ok(())
}

/// Une nouvelle erreur d'import a consigner. PAR-15 : une defaillance isolee
/// (une main, un fichier) n'interrompt jamais le reste de l'import, elle est
/// juste enregistree ici pour l'onglet Erreurs d'import.
pub struct NewImportError<'a> {
    pub file_id: i64,
    pub file_offset: Option<i64>,
    pub line_no: Option<i64>,
    pub code: &'a str,
    pub message: &'a str,
    pub raw_excerpt: Option<&'a str>,
    pub parser_version: &'a str,
    pub created_at: i64,
}

pub(crate) fn record_import_error(
    conn: &Connection,
    error: &NewImportError<'_>,
) -> Result<i64, StoreError> {
    conn.execute(
        "INSERT INTO import_errors (
            file_id, file_offset, line_no, code, message, raw_excerpt,
            parser_version, status, created_at
        ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'OPEN', ?8)",
        params![
            error.file_id,
            error.file_offset,
            error.line_no,
            error.code,
            error.message,
            error.raw_excerpt,
            error.parser_version,
            error.created_at,
        ],
    )?;
    Ok(conn.last_insert_rowid())
}

/// Une ligne de l'onglet Erreurs d'import (PRD §13.10), jointe au chemin de
/// son fichier source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportErrorRow {
    pub id: i64,
    pub file_id: i64,
    pub file_path: String,
    pub file_offset: Option<i64>,
    pub line_no: Option<i64>,
    pub code: String,
    pub message: String,
    pub raw_excerpt: Option<String>,
    pub parser_version: String,
    pub status: String,
    pub created_at: i64,
}

const SELECT_IMPORT_ERROR: &str = "SELECT e.id, e.file_id, f.path, e.file_offset, e.line_no, \
     e.code, e.message, e.raw_excerpt, e.parser_version, e.status, e.created_at \
     FROM import_errors e JOIN import_files f ON f.id = e.file_id";

fn row_to_import_error(row: &Row<'_>) -> rusqlite::Result<ImportErrorRow> {
    Ok(ImportErrorRow {
        id: row.get(0)?,
        file_id: row.get(1)?,
        file_path: row.get(2)?,
        file_offset: row.get(3)?,
        line_no: row.get(4)?,
        code: row.get(5)?,
        message: row.get(6)?,
        raw_excerpt: row.get(7)?,
        parser_version: row.get(8)?,
        status: row.get(9)?,
        created_at: row.get(10)?,
    })
}

/// Liste les erreurs d'import, la plus recente d'abord. `status` filtre
/// optionnellement (ex. `Some("OPEN")` pour l'onglet par defaut).
pub(crate) fn list_import_errors(
    conn: &Connection,
    status: Option<&str>,
) -> Result<Vec<ImportErrorRow>, StoreError> {
    let sql = format!(
        "{SELECT_IMPORT_ERROR} WHERE (?1 IS NULL OR e.status = ?1) \
         ORDER BY e.created_at DESC, e.id DESC"
    );
    let mut stmt = conn.prepare(&sql)?;
    let rows = stmt.query_map(params![status], row_to_import_error)?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

pub(crate) fn get_import_error(
    conn: &Connection,
    id: i64,
) -> Result<Option<ImportErrorRow>, StoreError> {
    let sql = format!("{SELECT_IMPORT_ERROR} WHERE e.id = ?1");
    conn.query_row(&sql, [id], row_to_import_error)
        .optional()
        .map_err(StoreError::from)
}

/// Change le statut d'une erreur (ex. `"IGNORED"` pour l'action Ignorer,
/// `"RESOLVED"` quand un reparse reussit).
pub(crate) fn set_import_error_status(
    conn: &Connection,
    id: i64,
    status: &str,
) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE import_errors SET status = ?1 WHERE id = ?2",
        params![status, id],
    )?;
    Ok(())
}

/// Ids des erreurs `OPEN` enregistrees par une autre version du parser que
/// `current_version`, au-dela de `after_id`, par ordre d'id (M9-0, reparse
/// automatique au demarrage, par lots).
pub(crate) fn list_stale_open_import_error_ids(
    conn: &Connection,
    current_version: &str,
    after_id: i64,
    limit: usize,
) -> Result<Vec<i64>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT id FROM import_errors
         WHERE status = 'OPEN' AND parser_version <> ?1 AND id > ?2
         ORDER BY id LIMIT ?3",
    )?;
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let rows = stmt.query_map(params![current_version, after_id, limit], |row| row.get(0))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Date une erreur de la version du parser qui l'a retentee, sans toucher au
/// code ni au message (M9-0, erreur sans texte brut a relire).
pub(crate) fn update_import_error_version(
    conn: &Connection,
    id: i64,
    parser_version: &str,
) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE import_errors SET parser_version = ?1 WHERE id = ?2",
        params![parser_version, id],
    )?;
    Ok(())
}

/// Met a jour le code/message/version d'une erreur apres une nouvelle
/// tentative de reparse toujours infructueuse (le statut reste `OPEN`).
pub(crate) fn update_import_error_failure(
    conn: &Connection,
    id: i64,
    code: &str,
    message: &str,
    parser_version: &str,
) -> Result<(), StoreError> {
    conn.execute(
        "UPDATE import_errors SET code = ?1, message = ?2, parser_version = ?3 WHERE id = ?4",
        params![code, message, parser_version, id],
    )?;
    Ok(())
}

/// Nombre d'erreurs d'import par code et par statut (M9-2, compteurs de
/// l'ecran Logs, charges sans la liste detaillee).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportErrorCount {
    pub code: String,
    pub status: String,
    pub count: i64,
}

pub(crate) fn count_import_errors(conn: &Connection) -> Result<Vec<ImportErrorCount>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT COALESCE(code, ''), COALESCE(status, 'OPEN'), COUNT(*) FROM import_errors
         GROUP BY 1, 2 ORDER BY 1, 2",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(ImportErrorCount {
            code: row.get(0)?,
            status: row.get(1)?,
            count: row.get(2)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Un groupe d'erreurs d'import : meme fichier, meme code (M9-2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ImportErrorGroup {
    pub file_id: i64,
    pub file_path: String,
    pub code: String,
    pub count: i64,
    pub last_created_at: i64,
}

/// Groupes d'erreurs par fichier puis par code, tries par chemin puis code.
/// `status` filtre optionnellement (`Some("OPEN")` par defaut a l'ecran).
pub(crate) fn list_import_error_groups(
    conn: &Connection,
    status: Option<&str>,
) -> Result<Vec<ImportErrorGroup>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT e.file_id, f.path, COALESCE(e.code, ''), COUNT(*), MAX(e.created_at)
         FROM import_errors e JOIN import_files f ON f.id = e.file_id
         WHERE (?1 IS NULL OR e.status = ?1)
         GROUP BY e.file_id, e.code
         ORDER BY f.path, e.code",
    )?;
    let rows = stmt.query_map(params![status], |row| {
        Ok(ImportErrorGroup {
            file_id: row.get(0)?,
            file_path: row.get(1)?,
            code: row.get(2)?,
            count: row.get(3)?,
            last_created_at: row.get(4)?,
        })
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Une page des erreurs d'un groupe, par ordre d'id (M9-2, liste paginee).
pub(crate) fn list_import_errors_in_group(
    conn: &Connection,
    file_id: i64,
    code: &str,
    status: Option<&str>,
    offset: usize,
    limit: usize,
) -> Result<Vec<ImportErrorRow>, StoreError> {
    let sql = format!(
        "{SELECT_IMPORT_ERROR} WHERE e.file_id = ?1 AND COALESCE(e.code, '') = ?2 \
         AND (?3 IS NULL OR e.status = ?3) ORDER BY e.id LIMIT ?4 OFFSET ?5"
    );
    let mut stmt = conn.prepare(&sql)?;
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let offset = i64::try_from(offset).unwrap_or(i64::MAX);
    let rows = stmt.query_map(
        params![file_id, code, status, limit, offset],
        row_to_import_error,
    )?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Ids des erreurs `OPEN` d'un groupe (M9-2, action "Reparser le groupe").
pub(crate) fn list_open_import_error_ids_in_group(
    conn: &Connection,
    file_id: i64,
    code: &str,
) -> Result<Vec<i64>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT id FROM import_errors
         WHERE file_id = ?1 AND COALESCE(code, '') = ?2 AND status = 'OPEN' ORDER BY id",
    )?;
    let rows = stmt.query_map(params![file_id, code], |row| row.get(0))?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Passe `IGNORED` toutes les erreurs `OPEN` d'un groupe (M9-2, action
/// "Ignorer le groupe"). Renvoie le nombre d'erreurs modifiees.
pub(crate) fn ignore_import_error_group(
    conn: &Connection,
    file_id: i64,
    code: &str,
) -> Result<usize, StoreError> {
    Ok(conn.execute(
        "UPDATE import_errors SET status = 'IGNORED'
         WHERE file_id = ?1 AND COALESCE(code, '') = ?2 AND status = 'OPEN'",
        params![file_id, code],
    )?)
}

/// Debut (premiere ligne comprise) du texte brut des erreurs `OPEN`, apres
/// `after_id`, par ordre d'id (M9-2, rattrapage des mains hors perimetre).
pub(crate) fn list_open_import_error_headers(
    conn: &Connection,
    after_id: i64,
    limit: usize,
) -> Result<Vec<(i64, String)>, StoreError> {
    let mut stmt = conn.prepare(
        "SELECT id, substr(raw_excerpt, 1, 1000) FROM import_errors
         WHERE status = 'OPEN' AND raw_excerpt IS NOT NULL AND id > ?1
         ORDER BY id LIMIT ?2",
    )?;
    let limit = i64::try_from(limit).unwrap_or(i64::MAX);
    let rows = stmt.query_map(params![after_id, limit], |row| {
        Ok((row.get(0)?, row.get(1)?))
    })?;
    let mut out = Vec::new();
    for row in rows {
        out.push(row?);
    }
    Ok(out)
}

/// Change le statut de plusieurs erreurs en une transaction (M9-2).
pub(crate) fn set_import_errors_status(
    conn: &mut Connection,
    ids: &[i64],
    status: &str,
) -> Result<(), StoreError> {
    let tx = conn.transaction()?;
    {
        let mut stmt = tx.prepare("UPDATE import_errors SET status = ?1 WHERE id = ?2")?;
        for id in ids {
            stmt.execute(params![status, id])?;
        }
    }
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::migrate::run_migrations;

    fn migrated_connection() -> Connection {
        let mut conn = Connection::open_in_memory().expect("in-memory sqlite connection");
        run_migrations(&mut conn).expect("migrations should apply");
        conn
    }

    fn sample_error(file_id: i64) -> NewImportError<'static> {
        NewImportError {
            file_id,
            file_offset: Some(120),
            line_no: Some(7),
            code: "UNKNOWN_LINE",
            message: "ligne inconnue",
            raw_excerpt: Some("Winamax Poker - ...corrompu..."),
            parser_version: "0.0.1",
            created_at: 1_000,
        }
    }

    #[test]
    fn upserting_the_same_path_twice_reuses_the_same_file_id() {
        let conn = migrated_connection();
        let first = upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 100, 10, 1).unwrap();
        let second = upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 200, 20, 2).unwrap();
        assert_eq!(first, second);

        let size: i64 = conn
            .query_row(
                "SELECT size FROM import_files WHERE id = ?1",
                [first],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(size, 200, "the second upsert should refresh the row");
    }

    #[test]
    fn records_and_lists_an_import_error_with_its_file_path() {
        let conn = migrated_connection();
        let file_id = upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 100, 10, 1).unwrap();
        let error_id = record_import_error(&conn, &sample_error(file_id)).unwrap();

        let open_errors = list_import_errors(&conn, Some("OPEN")).unwrap();
        assert_eq!(open_errors.len(), 1);
        assert_eq!(open_errors[0].id, error_id);
        assert_eq!(open_errors[0].file_path, "C:/hands/a.txt");
        assert_eq!(open_errors[0].code, "UNKNOWN_LINE");
        assert_eq!(open_errors[0].status, "OPEN");

        let fetched = get_import_error(&conn, error_id).unwrap().unwrap();
        assert_eq!(fetched, open_errors[0]);
    }

    #[test]
    fn get_import_error_returns_none_for_an_unknown_id() {
        let conn = migrated_connection();
        assert_eq!(get_import_error(&conn, 999).unwrap(), None);
    }

    #[test]
    fn list_import_errors_without_a_status_filter_returns_everything() {
        let conn = migrated_connection();
        let file_id = upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 100, 10, 1).unwrap();
        let id = record_import_error(&conn, &sample_error(file_id)).unwrap();
        set_import_error_status(&conn, id, "IGNORED").unwrap();

        assert_eq!(list_import_errors(&conn, Some("OPEN")).unwrap().len(), 0);
        assert_eq!(list_import_errors(&conn, None).unwrap().len(), 1);
    }

    #[test]
    fn set_import_error_status_updates_only_the_status() {
        let conn = migrated_connection();
        let file_id = upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 100, 10, 1).unwrap();
        let id = record_import_error(&conn, &sample_error(file_id)).unwrap();

        set_import_error_status(&conn, id, "RESOLVED").unwrap();

        let row = get_import_error(&conn, id).unwrap().unwrap();
        assert_eq!(row.status, "RESOLVED");
        assert_eq!(row.code, "UNKNOWN_LINE", "other columns must be untouched");
    }

    #[test]
    fn update_import_error_failure_refreshes_code_message_and_version() {
        let conn = migrated_connection();
        let file_id = upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 100, 10, 1).unwrap();
        let id = record_import_error(&conn, &sample_error(file_id)).unwrap();

        update_import_error_failure(&conn, id, "CHIP_MISMATCH", "toujours faux", "0.0.2").unwrap();

        let row = get_import_error(&conn, id).unwrap().unwrap();
        assert_eq!(row.code, "CHIP_MISMATCH");
        assert_eq!(row.message, "toujours faux");
        assert_eq!(row.parser_version, "0.0.2");
        assert_eq!(
            row.status, "OPEN",
            "a failed reparse must not change the status"
        );
    }

    #[test]
    fn get_import_file_progress_is_none_for_an_unknown_path() {
        let conn = migrated_connection();
        assert_eq!(
            get_import_file_progress(&conn, "C:/hands/unknown.txt").unwrap(),
            None
        );
    }

    #[test]
    fn update_import_file_progress_advances_offset_and_size() {
        let conn = migrated_connection();
        let file_id = upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 0, 10, 1).unwrap();

        update_import_file_progress(&conn, file_id, 500, 500, 2).unwrap();

        let progress = get_import_file_progress(&conn, "C:/hands/a.txt")
            .unwrap()
            .unwrap();
        assert_eq!(progress.file_id, file_id);
        assert_eq!(progress.last_offset, 500);
    }

    #[test]
    fn marking_a_file_missing_excludes_it_from_tracked_paths_until_it_reappears() {
        let conn = migrated_connection();
        upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 100, 10, 1).unwrap();
        upsert_import_file(&conn, "C:/hands/b.txt", "HANDS", 100, 10, 1).unwrap();

        mark_import_file_missing(&conn, "C:/hands/a.txt", 2).unwrap();
        assert_eq!(
            list_tracked_hand_file_paths(&conn).unwrap(),
            vec!["C:/hands/b.txt".to_string()]
        );

        // The file reappears at the same path (renamed back, or recreated):
        // a fresh upsert must bring it back to 'OK'.
        upsert_import_file(&conn, "C:/hands/a.txt", "HANDS", 120, 30, 3).unwrap();
        let mut tracked = list_tracked_hand_file_paths(&conn).unwrap();
        tracked.sort();
        assert_eq!(
            tracked,
            vec!["C:/hands/a.txt".to_string(), "C:/hands/b.txt".to_string()]
        );
    }

    #[test]
    fn counts_and_groups_errors_by_file_then_code() {
        let conn = migrated_connection();
        let a = upsert_import_file(&conn, "C:/b.txt", "HANDS", 1, 1, 1).unwrap();
        let b = upsert_import_file(&conn, "C:/a.txt", "HANDS", 1, 1, 1).unwrap();
        for _ in 0..3 {
            record_import_error(&conn, &sample_error(a)).unwrap();
        }
        let chip = NewImportError {
            code: "CHIP_MISMATCH",
            ..sample_error(a)
        };
        let chip_id = record_import_error(&conn, &chip).unwrap();
        record_import_error(&conn, &sample_error(b)).unwrap();
        set_import_error_status(&conn, chip_id, "IGNORED").unwrap();

        let counts = count_import_errors(&conn).unwrap();
        assert_eq!(
            counts,
            vec![
                ImportErrorCount {
                    code: "CHIP_MISMATCH".into(),
                    status: "IGNORED".into(),
                    count: 1
                },
                ImportErrorCount {
                    code: "UNKNOWN_LINE".into(),
                    status: "OPEN".into(),
                    count: 4
                },
            ]
        );

        let open = list_import_error_groups(&conn, Some("OPEN")).unwrap();
        let summary: Vec<_> = open
            .iter()
            .map(|g| (g.file_path.as_str(), g.code.as_str(), g.count))
            .collect();
        assert_eq!(
            summary,
            vec![
                ("C:/a.txt", "UNKNOWN_LINE", 1),
                ("C:/b.txt", "UNKNOWN_LINE", 3)
            ]
        );
        assert_eq!(list_import_error_groups(&conn, None).unwrap().len(), 3);
    }

    #[test]
    fn pages_through_a_group_and_ignores_it_at_once() {
        let mut conn = migrated_connection();
        let file = upsert_import_file(&conn, "C:/a.txt", "HANDS", 1, 1, 1).unwrap();
        let ids: Vec<i64> = (0..5)
            .map(|_| record_import_error(&conn, &sample_error(file)).unwrap())
            .collect();

        let page =
            list_import_errors_in_group(&conn, file, "UNKNOWN_LINE", Some("OPEN"), 2, 2).unwrap();
        assert_eq!(
            page.iter().map(|r| r.id).collect::<Vec<_>>(),
            ids[2..4].to_vec()
        );
        assert_eq!(
            list_open_import_error_ids_in_group(&conn, file, "UNKNOWN_LINE").unwrap(),
            ids
        );

        set_import_errors_status(&mut conn, &ids[..1], "RESOLVED").unwrap();
        assert_eq!(
            ignore_import_error_group(&conn, file, "UNKNOWN_LINE").unwrap(),
            4
        );
        assert!(list_import_error_groups(&conn, Some("OPEN"))
            .unwrap()
            .is_empty());
        assert_eq!(
            get_import_error(&conn, ids[0]).unwrap().unwrap().status,
            "RESOLVED"
        );
    }

    #[test]
    fn lists_the_headers_of_open_errors_after_an_id() {
        let conn = migrated_connection();
        let file = upsert_import_file(&conn, "C:/a.txt", "HANDS", 1, 1, 1).unwrap();
        let first = record_import_error(&conn, &sample_error(file)).unwrap();
        let no_raw = NewImportError {
            raw_excerpt: None,
            ..sample_error(file)
        };
        record_import_error(&conn, &no_raw).unwrap();
        let third = record_import_error(&conn, &sample_error(file)).unwrap();

        let headers = list_open_import_error_headers(&conn, first, 10).unwrap();
        assert_eq!(
            headers,
            vec![(third, "Winamax Poker - ...corrompu...".to_string())]
        );
    }
}
