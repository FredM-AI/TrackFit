//! Commandes IPC d'import en masse (M2-3) : `import_paths` lance l'import et
//! emet la progression sur `import://progress`, `cancel_import` l'interrompt
//! proprement. Le pipeline lui-meme vit dans `gr-ingest` (testable sans Tauri).

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use gr_ingest::{run_import, CancelToken, ImportProgress, ImportSummary};
use gr_store::Store;
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use ts_rs::TS;

use crate::analytics_duckdb::AnalyticsSyncState;
use crate::command_error::{CommandError, ErrorCode};

/// Etat partage par les commandes d'import (gere par Tauri, `app.manage`).
pub struct ImportState {
    pub store: Arc<Store>,
    pub cancel: CancelToken,
    /// Un import en masse est en cours (M8-1) : un seul a la fois, pour que
    /// `cancel_import` vise sans ambiguite l'import affiche a l'ecran.
    pub running: AtomicBool,
}

/// Marque un import en cours tant qu'il est vivant (M8-1) ; libere le
/// verrou meme si l'import echoue.
struct RunningGuard<'a>(&'a AtomicBool);

impl<'a> RunningGuard<'a> {
    /// `None` si un import est deja en cours.
    fn try_begin(flag: &'a AtomicBool) -> Option<Self> {
        flag.compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
            .ok()
            .map(|_| Self(flag))
    }
}

impl Drop for RunningGuard<'_> {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct ImportProgressPayload {
    pub files_total: usize,
    pub files_done: usize,
    pub hands_inserted: usize,
    pub hands_duplicate: usize,
    pub hands_failed: usize,
    /// Mains hors perimetre (Omaha) ignorees sans erreur (M9-2).
    pub hands_skipped: usize,
}

impl From<&ImportProgress> for ImportProgressPayload {
    fn from(progress: &ImportProgress) -> Self {
        Self {
            files_total: progress.files_total,
            files_done: progress.files_done,
            hands_inserted: progress.hands_inserted,
            hands_duplicate: progress.hands_duplicate,
            hands_failed: progress.hands_failed,
            hands_skipped: progress.hands_skipped,
        }
    }
}

/// Rapport final renvoye au frontend (PRD §8.4 point 4, M2-6 pour les summaries).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ImportSummaryPayload {
    pub files_scanned: usize,
    pub files_imported: usize,
    pub hands_inserted: usize,
    pub hands_duplicate: usize,
    pub hands_failed: usize,
    /// Mains hors perimetre (Omaha) ignorees sans erreur (M9-2).
    pub hands_skipped: usize,
    pub summaries_attached: usize,
    pub summaries_failed: usize,
    pub cancelled: bool,
}

impl From<ImportSummary> for ImportSummaryPayload {
    fn from(summary: ImportSummary) -> Self {
        Self {
            files_scanned: summary.files_scanned,
            files_imported: summary.files_imported,
            hands_inserted: summary.hands_inserted,
            hands_duplicate: summary.hands_duplicate,
            hands_failed: summary.hands_failed,
            hands_skipped: summary.hands_skipped,
            summaries_attached: summary.summaries_attached,
            summaries_failed: summary.summaries_failed,
            cancelled: summary.cancelled,
        }
    }
}

/// Lance un import sur les dossiers/fichiers donnes et emet `import://progress`
/// apres chaque fichier traite.
#[tauri::command(async)]
pub fn import_paths(
    app: AppHandle,
    state: State<'_, ImportState>,
    sync_state: State<'_, AnalyticsSyncState>,
    paths: Vec<PathBuf>,
) -> Result<ImportSummaryPayload, CommandError> {
    let Some(_running) = RunningGuard::try_begin(&state.running) else {
        return Err(CommandError::new(ErrorCode::ImportAlreadyRunning));
    };
    state.cancel.reset();
    let summary = run_import(&state.store, &paths, &state.cancel, |progress| {
        let _ = app.emit("import://progress", ImportProgressPayload::from(progress));
    })
    .map_err(|e| {
        tracing::error!("echec de l'import : {e}");
        CommandError::from(e)
    })?;
    // M8-7 : nombres seulement, jamais le contenu des mains (R-PRIVACY).
    if summary.hands_failed > 0 || summary.summaries_failed > 0 {
        tracing::warn!(
            hands_failed = summary.hands_failed,
            summaries_failed = summary.summaries_failed,
            "import termine avec des erreurs (voir l'onglet Erreurs d'import)"
        );
    }
    tracing::info!(
        files = summary.files_imported,
        hands_inserted = summary.hands_inserted,
        cancelled = summary.cancelled,
        "import termine"
    );
    if summary.hands_inserted > 0 {
        // M7-6 : signale la synchronisation DuckDB (debattue 5 s, no-op
        // sans la feature analytics-duckdb).
        sync_state.notify();
    }
    Ok(summary.into())
}

/// `true` si un import en masse est en cours (M8-1 : l'ecran Parametres le
/// reaffiche avec son bouton Annuler apres un changement d'ecran).
#[tauri::command(async)]
pub fn is_import_running(state: State<'_, ImportState>) -> bool {
    state.running.load(Ordering::SeqCst)
}

/// Demande l'arret d'un import en cours (termine le fichier entame).
#[tauri::command(async)]
pub fn cancel_import(state: State<'_, ImportState>) {
    state.cancel.cancel();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_one_import_can_run_at_a_time() {
        let flag = AtomicBool::new(false);
        let first = RunningGuard::try_begin(&flag);
        assert!(first.is_some());
        assert!(RunningGuard::try_begin(&flag).is_none());
        drop(first);
        assert!(!flag.load(Ordering::SeqCst));
        assert!(RunningGuard::try_begin(&flag).is_some());
    }
}
