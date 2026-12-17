#![warn(clippy::pedantic)]

//! Pipeline d'import en masse (M2-3) : decouverte des fichiers, parsing,
//! ecriture par lots dans `gr-store`, progression, annulation, rapport final.
//! Rattachement des summaries aux tournois (M2-6). Detection des comptes
//! Winamax locaux pour l'assistant de premier lancement (M3-1).

mod accounts;
mod error;
mod import;
mod incremental;
mod scan;
mod summary;
mod watch;

pub use accounts::{detect_winamax_accounts, WinamaxAccount};
pub use error::IngestError;
pub use import::{
    ignore_out_of_scope_import_errors, reparse_import_error, reparse_import_error_group,
    reparse_stale_import_errors, run_import, CancelToken, ImportFailure, ImportProgress,
    ImportSummary, ReparseOutcome, ReparseReport,
};
pub use scan::{discover_hand_files, discover_summary_files};
pub use summary::{import_new_or_changed_summaries, import_summaries, SummaryImportSummary};
pub use watch::{spawn_watcher, WatchTick, WatcherHandle};
