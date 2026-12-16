use std::path::PathBuf;

use thiserror::Error;

/// Erreur de stockage (ouverture de la base, migrations, pool de connexions).
/// R-NOPANIC : toute defaillance SQLite ou systeme de fichiers est typee ici,
/// jamais de `unwrap()`/`expect()` en dehors des tests.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("impossible de creer le dossier de donnees {path}: {source}")]
    CreateDataDir {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("erreur SQLite: {0}")]
    Sqlite(#[from] rusqlite::Error),

    #[error("erreur de pool de connexions: {0}")]
    Pool(#[from] r2d2::Error),

    #[error("erreur de compression zstd du texte brut d'une main: {0}")]
    Codec(#[from] std::io::Error),

    /// R-SCHEMA : une migration deja appliquee ne doit jamais etre modifiee.
    /// Cette erreur protege contre une derive silencieuse du schema.
    #[error(
        "la migration {version} est deja appliquee avec un contenu different \
         (une migration mergee ne doit jamais etre modifiee, R-SCHEMA)"
    )]
    MigrationChecksumMismatch { version: String },

    /// M8-2 : lecture/ecriture d'un fichier de sauvegarde ou de restauration.
    #[error("fichier de sauvegarde {path}: {source}")]
    BackupFile {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    /// M8-2 : `PRAGMA integrity_check` n'a pas renvoye `ok` sur une copie.
    #[error("la copie {path} est corrompue (integrity_check : {result})")]
    BackupIntegrity { path: PathBuf, result: String },

    /// M8-2 : sauvegarde demandee pour restauration introuvable.
    #[error("sauvegarde introuvable : {name}")]
    UnknownBackup { name: String },
}
