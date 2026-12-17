//! Erreurs renvoyees par les commandes Tauri (M9-5, PRD §17.5).
//!
//! Une commande ne renvoie jamais de texte libre a afficher : seulement un
//! code stable et ses parametres, traduits cote UI (`errors.<code>` dans
//! `ui/src/locales`). Le texte technique complet part dans le journal
//! (WARN), sans contenu de main (R-PRIVACY).

use std::collections::BTreeMap;
use std::fmt;

use serde::Serialize;
use ts_rs::TS;

/// Codes d'erreur connus de l'UI (une cle de traduction par code).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// Erreur inattendue : texte generique et renvoi vers le journal.
    Internal,
    /// Lecture ou ecriture de la base impossible.
    DatabaseError,
    /// Dossier de donnees impossible a creer ou a ouvrir (`path`).
    DataDirUnavailable,
    /// Un import est deja en cours.
    ImportAlreadyRunning,
    /// Valeur de reglage refusee.
    InvalidSetting,
    /// Langue d'interface non prise en charge.
    UnsupportedLanguage,
    /// Fichier de sauvegarde illisible ou impossible a ecrire (`path`).
    BackupFileError,
    /// Sauvegarde corrompue (`name`).
    BackupCorrupted,
    /// Sauvegarde introuvable (`name`).
    BackupNotFound,
    /// Erreur d'import introuvable (deja traitee ou supprimee).
    ImportErrorNotFound,
    /// Erreur d'import sans texte conserve : rien a relire.
    ImportErrorNotReparsable,
    /// Index analytique indisponible dans cette version ou a ce lancement.
    AnalyticsUnavailable,
    /// Fichier ou dossier illisible (`path` si connu).
    FileUnreadable,
}

/// Erreur d'une commande Tauri : code et parametres pour la traduction.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct CommandError {
    pub code: ErrorCode,
    pub params: BTreeMap<String, String>,
}

impl CommandError {
    /// Erreur sans parametre.
    pub fn new(code: ErrorCode) -> Self {
        Self {
            code,
            params: BTreeMap::new(),
        }
    }

    /// Ajoute un parametre d'interpolation (ex. `path`, `name`).
    #[must_use]
    pub fn with(mut self, key: &str, value: impl Into<String>) -> Self {
        self.params.insert(key.to_string(), value.into());
        self
    }

    /// Code `internal`, apres avoir journalise le detail technique.
    #[cfg_attr(not(feature = "analytics-duckdb"), allow(dead_code))]
    pub fn internal(detail: impl fmt::Display) -> Self {
        logged(ErrorCode::Internal, &detail)
    }
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?} {:?}", self.code, self.params)
    }
}

fn logged(code: ErrorCode, detail: &dyn fmt::Display) -> CommandError {
    tracing::warn!("commande en echec ({code:?}) : {detail}");
    CommandError::new(code)
}

impl From<gr_store::StoreError> for CommandError {
    fn from(e: gr_store::StoreError) -> Self {
        use gr_store::StoreError as S;
        let code = match &e {
            S::Sqlite(_) | S::Pool(_) => ErrorCode::DatabaseError,
            S::CreateDataDir { .. } => ErrorCode::DataDirUnavailable,
            S::BackupFile { .. } => ErrorCode::BackupFileError,
            S::BackupIntegrity { .. } => ErrorCode::BackupCorrupted,
            S::UnknownBackup { .. } => ErrorCode::BackupNotFound,
            S::Codec(_) | S::MigrationChecksumMismatch { .. } => ErrorCode::Internal,
        };
        let err = logged(code, &e);
        match e {
            S::CreateDataDir { path, .. } | S::BackupFile { path, .. } => {
                err.with("path", path.display().to_string())
            }
            S::BackupIntegrity { path, .. } => err.with(
                "name",
                path.file_name()
                    .map_or_else(String::new, |n| n.to_string_lossy().into_owned()),
            ),
            S::UnknownBackup { name } => err.with("name", name),
            _ => err,
        }
    }
}

impl From<gr_ingest::IngestError> for CommandError {
    fn from(e: gr_ingest::IngestError) -> Self {
        use gr_ingest::IngestError as I;
        match e {
            I::Store(store) => store.into(),
            I::ImportErrorNotFound(_) => logged(ErrorCode::ImportErrorNotFound, &e),
            I::NoRawExcerpt(_) => logged(ErrorCode::ImportErrorNotReparsable, &e),
        }
    }
}

impl From<gr_analytics::AnalyticsError> for CommandError {
    fn from(e: gr_analytics::AnalyticsError) -> Self {
        logged(ErrorCode::DatabaseError, &e)
    }
}

impl From<serde_json::Error> for CommandError {
    fn from(e: serde_json::Error) -> Self {
        logged(ErrorCode::Internal, &e)
    }
}

impl From<std::io::Error> for CommandError {
    fn from(e: std::io::Error) -> Self {
        logged(ErrorCode::FileUnreadable, &e)
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    #[test]
    fn store_errors_become_stable_codes_with_their_parameters() {
        let unknown: CommandError = gr_store::StoreError::UnknownBackup {
            name: "graphite-2026-12-01.db.zst".into(),
        }
        .into();
        assert_eq!(unknown.code, ErrorCode::BackupNotFound);
        assert_eq!(unknown.params["name"], "graphite-2026-12-01.db.zst");

        let io = std::io::Error::new(std::io::ErrorKind::PermissionDenied, "denied");
        let dir: CommandError = gr_store::StoreError::CreateDataDir {
            path: PathBuf::from("C:/data"),
            source: io,
        }
        .into();
        assert_eq!(dir.code, ErrorCode::DataDirUnavailable);
        assert_eq!(dir.params["path"], "C:/data");

        let sqlite: CommandError =
            gr_store::StoreError::Sqlite(rusqlite::Error::InvalidQuery).into();
        assert_eq!(sqlite.code, ErrorCode::DatabaseError);
        assert!(sqlite.params.is_empty(), "no technical text reaches the UI");
    }

    #[test]
    fn ingest_errors_map_to_import_error_codes() {
        let not_found: CommandError = gr_ingest::IngestError::ImportErrorNotFound(7).into();
        assert_eq!(not_found.code, ErrorCode::ImportErrorNotFound);
        let wrapped: CommandError =
            gr_ingest::IngestError::Store(gr_store::StoreError::UnknownBackup { name: "x".into() })
                .into();
        assert_eq!(wrapped.code, ErrorCode::BackupNotFound);
    }

    #[test]
    fn serializes_as_code_and_params_for_the_ui() {
        let json = serde_json::to_string(
            &CommandError::new(ErrorCode::ImportAlreadyRunning).with("n", "1"),
        )
        .expect("serializable");
        assert_eq!(
            json,
            r#"{"code":"import_already_running","params":{"n":"1"}}"#
        );
    }
}
