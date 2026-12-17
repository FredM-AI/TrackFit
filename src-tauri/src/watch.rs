//! Watcher temps reel (M3-2) : (re)demarre `gr_ingest::spawn_watcher` sur les
//! dossiers persistes (`settings.watched_roots`, ecrits a la fin de
//! l'assistant de premier lancement, M3-1) et emet `hands://new` quand de
//! nouvelles mains sont inserees.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use gr_ingest::WatcherHandle;
use gr_store::Store;
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};
use ts_rs::TS;

use crate::analytics_duckdb::AnalyticsSyncState;
use crate::command_error::CommandError;
use crate::import::ImportState;

const WATCHED_ROOTS_SETTING_KEY: &str = "watched_roots";

/// Etat courant du watcher (M3-3, barre d'etat + menu tray "Pause/Reprendre
/// l'import").
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, TS)]
#[serde(rename_all = "lowercase")]
pub enum WatcherRunState {
    /// Aucun dossier connu (assistant de premier lancement pas encore fait).
    Idle,
    /// Le watcher tourne.
    Active,
    /// Des dossiers sont connus mais le watcher a ete arrete par l'utilisateur
    /// (menu tray).
    Paused,
}

struct WatcherInner {
    handle: Option<WatcherHandle>,
    run_state: WatcherRunState,
}

/// Poignee du watcher courant, geree par Tauri (`app.manage`).
pub struct WatcherState(Mutex<WatcherInner>);

impl Default for WatcherState {
    fn default() -> Self {
        Self(Mutex::new(WatcherInner {
            handle: None,
            run_state: WatcherRunState::Idle,
        }))
    }
}

impl WatcherState {
    #[must_use]
    pub fn run_state(&self) -> WatcherRunState {
        self.lock().run_state
    }

    fn lock(&self) -> MutexGuard<'_, WatcherInner> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Debug, Clone, Serialize, TS)]
pub struct HandsNewPayload {
    pub hands_inserted: usize,
    /// Resultats de tournois rattaches pendant ce passage (M8-12).
    pub summaries_attached: usize,
}

/// Relit `settings.watched_roots` (vide si jamais ecrit) et demarre le
/// watcher dessus. Appelee une fois au demarrage de l'app.
pub fn start_from_persisted_roots(
    app: &AppHandle,
    store: &Arc<Store>,
    watcher_state: &WatcherState,
) {
    let roots = read_watched_roots(store);
    if roots.is_empty() {
        return;
    }
    if crate::app_settings::realtime_import_enabled(store) {
        respawn(app, Arc::clone(store), roots, watcher_state);
    } else {
        // M8-1 : import temps reel desactive dans Parametres (persistant).
        watcher_state.lock().run_state = WatcherRunState::Paused;
    }
}

/// Active ou coupe l'import temps reel (M8-1 : Parametres › Import, et menu
/// de la zone de notification). Le choix est deja enregistre par l'appelant.
pub fn apply_realtime_import(
    app: &AppHandle,
    store: &Arc<Store>,
    watcher_state: &WatcherState,
    enabled: bool,
) {
    if enabled {
        if watcher_state.run_state() == WatcherRunState::Paused {
            resume(app, store, watcher_state);
        }
    } else {
        pause(watcher_state);
    }
}

pub(crate) fn read_watched_roots(store: &Store) -> Vec<PathBuf> {
    let Ok(Some(json)) = store.get_setting(WATCHED_ROOTS_SETTING_KEY) else {
        return Vec::new();
    };
    serde_json::from_str::<Vec<String>>(&json)
        .unwrap_or_default()
        .into_iter()
        .map(PathBuf::from)
        .collect()
}

fn respawn(app: &AppHandle, store: Arc<Store>, roots: Vec<PathBuf>, watcher_state: &WatcherState) {
    let app_handle = app.clone();
    let handle = gr_ingest::spawn_watcher(store, roots, move |tick| {
        // M8-7 : nombres seulement, jamais le contenu des mains (R-PRIVACY).
        if tick.hands_failed > 0 {
            tracing::warn!(
                hands_failed = tick.hands_failed,
                "mains en erreur pendant l'import temps reel (voir l'onglet Erreurs d'import)"
            );
        }
        // M8-12 : un summary rattache change aussi les resultats affiches.
        if tick.hands_inserted > 0 || tick.summaries_attached > 0 {
            let _ = app_handle.emit(
                "hands://new",
                HandsNewPayload {
                    hands_inserted: tick.hands_inserted,
                    summaries_attached: tick.summaries_attached,
                },
            );
            // M7-6 : signale la synchronisation DuckDB (debattue 5 s cote
            // AnalyticsSyncState, no-op sans la feature analytics-duckdb).
            app_handle.state::<AnalyticsSyncState>().notify();
        }
    });
    let mut inner = watcher_state.lock();
    inner.handle = Some(handle);
    inner.run_state = WatcherRunState::Active;
}

/// Arrete le watcher sans oublier les dossiers surveilles (menu tray "Pause
/// l'import", M3-3). Sans effet si deja `Idle`/`Paused`.
pub fn pause(watcher_state: &WatcherState) {
    let mut inner = watcher_state.lock();
    if inner.run_state != WatcherRunState::Active {
        return;
    }
    inner.handle = None; // le Drop de WatcherHandle arrete le thread.
    inner.run_state = WatcherRunState::Paused;
}

/// Redemarre le watcher sur les dossiers persistes (menu tray "Reprendre
/// l'import", M3-3). Sans effet si `Idle` (aucun dossier connu).
pub fn resume(app: &AppHandle, store: &Arc<Store>, watcher_state: &WatcherState) {
    if watcher_state.run_state() != WatcherRunState::Paused {
        return;
    }
    let roots = read_watched_roots(store);
    if !roots.is_empty() {
        respawn(app, Arc::clone(store), roots, watcher_state);
    }
}

/// Dossiers surveilles actuellement persistes (M8-1, section Dossiers des
/// Parametres).
#[tauri::command(async)]
pub fn get_watched_roots(state: State<'_, ImportState>) -> Vec<String> {
    read_watched_roots(&state.store)
        .into_iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// `true` si `path` designe un dossier existant (M8-1 : validation d'un
/// ajout manuel avant de l'enregistrer, message traduit cote UI).
#[tauri::command(async)]
pub fn folder_exists(path: String) -> bool {
    std::path::Path::new(path.trim()).is_dir()
}

/// Nettoie une liste de dossiers saisie ou choisie dans l'UI (M8-1) :
/// espaces retires, entrees vides ignorees, doublons supprimes sans tenir
/// compte de la casse (chemins Windows), ordre d'origine conserve.
fn normalize_roots(roots: Vec<String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    roots
        .into_iter()
        .map(|r| r.trim().to_string())
        .filter(|r| !r.is_empty() && seen.insert(r.to_lowercase()))
        .collect()
}

/// Persiste les dossiers a surveiller en temps reel (assistant M3-1, section
/// Dossiers des Parametres M8-1) et (re)demarre le watcher dessus
/// immediatement, sans attendre un redemarrage de l'app. Une liste vide
/// arrete la surveillance (M8-1 : retrait du dernier dossier).
#[tauri::command(async)]
pub fn set_watched_roots(
    app: AppHandle,
    state: State<'_, ImportState>,
    watcher_state: State<'_, WatcherState>,
    roots: Vec<String>,
) -> Result<(), CommandError> {
    let roots = normalize_roots(roots);
    let json = serde_json::to_string(&roots).map_err(CommandError::from)?;
    state
        .store
        .set_setting(WATCHED_ROOTS_SETTING_KEY, &json)
        .map_err(CommandError::from)?;

    let paths: Vec<PathBuf> = roots.into_iter().map(PathBuf::from).collect();
    if paths.is_empty() {
        stop(&watcher_state);
    } else if crate::app_settings::realtime_import_enabled(&state.store) {
        respawn(&app, Arc::clone(&state.store), paths, &watcher_state);
    } else {
        // M8-1 : dossiers enregistres, mais import temps reel desactive.
        stop(&watcher_state);
        watcher_state.lock().run_state = WatcherRunState::Paused;
    }
    Ok(())
}

/// Arrete le watcher et oublie qu'il tournait (plus aucun dossier surveille).
fn stop(watcher_state: &WatcherState) {
    let mut inner = watcher_state.lock();
    inner.handle = None; // le Drop de WatcherHandle arrete le thread.
    inner.run_state = WatcherRunState::Idle;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalize_roots_trims_drops_empty_and_dedupes_case_insensitively() {
        let roots = vec![
            "  C:\\Users\\fred\\history  ".to_string(),
            String::new(),
            "   ".to_string(),
            "c:\\users\\FRED\\history".to_string(),
            "D:\\other".to_string(),
        ];
        assert_eq!(
            normalize_roots(roots),
            vec![
                "C:\\Users\\fred\\history".to_string(),
                "D:\\other".to_string()
            ]
        );
    }

    #[test]
    fn folder_exists_only_for_existing_directories() {
        let dir = std::env::temp_dir();
        assert!(folder_exists(format!("  {}  ", dir.display())));
        assert!(!folder_exists(
            dir.join("graphite-does-not-exist-m8-1")
                .display()
                .to_string()
        ));
        let file = dir.join("graphite-m8-1-file.txt");
        std::fs::write(&file, "x").expect("temp file");
        assert!(!folder_exists(file.display().to_string()));
        let _ = std::fs::remove_file(file);
    }
}
