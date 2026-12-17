//! Parametres › Maintenance (M8-1, PRD §13.9) : chemin des donnees (exige
//! par l'ADR-007), taille de la base et compactage (`VACUUM`).

use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::command_error::CommandError;
use crate::import::ImportState;

#[derive(Debug, Clone, Serialize, TS)]
pub struct MaintenanceInfoPayload {
    pub data_dir: String,
    /// Dossier des journaux (`<data_dir>/logs`, M2-5/M8-7).
    pub logs_dir: String,
    #[ts(type = "number")]
    pub database_size_bytes: u64,
}

/// Chemin des donnees et taille de la base.
#[tauri::command(async)]
pub fn get_maintenance_info(state: State<'_, ImportState>) -> MaintenanceInfoPayload {
    MaintenanceInfoPayload {
        data_dir: state.store.data_dir().to_string_lossy().into_owned(),
        logs_dir: crate::logs::log_dir(state.store.data_dir())
            .to_string_lossy()
            .into_owned(),
        database_size_bytes: state.store.database_size_bytes(),
    }
}

/// Compacte la base et renvoie les informations a jour.
#[tauri::command(async)]
pub fn vacuum_database(
    state: State<'_, ImportState>,
) -> Result<MaintenanceInfoPayload, CommandError> {
    let before = state.store.database_size_bytes();
    state.store.vacuum().map_err(|e| {
        tracing::error!("echec du compactage de la base : {e}");
        CommandError::from(e)
    })?;
    let after = state.store.database_size_bytes();
    tracing::info!(before, after, "base compactee");
    Ok(MaintenanceInfoPayload {
        data_dir: state.store.data_dir().to_string_lossy().into_owned(),
        logs_dir: crate::logs::log_dir(state.store.data_dir())
            .to_string_lossy()
            .into_owned(),
        database_size_bytes: after,
    })
}
