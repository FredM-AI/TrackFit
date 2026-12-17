//! Sauvegardes (M8-2, PRD §17.2, D33) : planificateur mensuel (le 1er a
//! 12:00 heure de Paris, ou au premier lancement suivant ; decision du 16/12), commandes de la
//! section « Sauvegardes » des Parametres, et evenement `backup://done`.

use std::sync::Arc;
use std::time::Duration;

use gr_store::{BackupInfo, BackupKind, Store};
use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use ts_rs::TS;

use crate::command_error::CommandError;
use crate::import::ImportState;

/// Intervalle de verification de l'echeance (l'app peut rester ouverte
/// pendant le creneau du 1er du mois a midi).
const CHECK_INTERVAL: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Serialize, TS)]
pub struct BackupPayload {
    pub file_name: String,
    #[ts(type = "number")]
    pub created_at_ms: i64,
    /// `monthly` | `manual` | `premigration`.
    pub kind: String,
    #[ts(type = "number")]
    pub size_bytes: u64,
}

impl From<BackupInfo> for BackupPayload {
    fn from(info: BackupInfo) -> Self {
        Self {
            file_name: info.file_name,
            created_at_ms: info.created_at_ms,
            kind: info.kind.tag().to_string(),
            size_bytes: info.size_bytes,
        }
    }
}

/// Fait une sauvegarde mensuelle si elle est due, puis reverifie
/// regulierement. Thread de fond, demarre une fois au lancement.
pub fn start_scheduler(app: AppHandle, store: Arc<Store>) {
    std::thread::spawn(move || loop {
        let latest = store
            .list_backups()
            .ok()
            .and_then(|b| b.first().map(|b| b.created_at_ms));
        let settings = crate::app_settings::read(&store);
        if gr_store::is_monthly_backup_due(
            crate::now_ms(),
            latest,
            settings.backup_day,
            settings.backup_hour,
        ) {
            match store.backup_now(BackupKind::Monthly) {
                Ok(info) => {
                    tracing::info!(
                        file = %info.file_name,
                        size_bytes = info.size_bytes,
                        "sauvegarde mensuelle terminee"
                    );
                    let _ = app.emit("backup://done", BackupPayload::from(info));
                }
                Err(e) => tracing::error!("echec de la sauvegarde mensuelle : {e}"),
            }
        }
        std::thread::sleep(CHECK_INTERVAL);
    });
}

/// Sauvegardes presentes, la plus recente d'abord.
#[tauri::command(async)]
pub fn list_backups(state: State<'_, ImportState>) -> Result<Vec<BackupPayload>, CommandError> {
    state
        .store
        .list_backups()
        .map(|b| b.into_iter().map(BackupPayload::from).collect())
        .map_err(CommandError::from)
}

/// « Sauvegarder maintenant ».
#[tauri::command(async)]
pub fn backup_now(
    app: AppHandle,
    state: State<'_, ImportState>,
) -> Result<BackupPayload, CommandError> {
    let info = state.store.backup_now(BackupKind::Manual).map_err(|e| {
        tracing::error!("echec de la sauvegarde manuelle : {e}");
        CommandError::from(e)
    })?;
    tracing::info!(file = %info.file_name, "sauvegarde manuelle terminee");
    let payload = BackupPayload::from(info);
    let _ = app.emit("backup://done", payload.clone());
    Ok(payload)
}

/// Programme la restauration de `file_name` puis redemarre l'application :
/// la base est remplacee au demarrage, avant d'etre rouverte (la base
/// courante est conservee a cote).
#[tauri::command(async)]
pub fn restore_backup(
    app: AppHandle,
    state: State<'_, ImportState>,
    file_name: String,
) -> Result<(), CommandError> {
    state
        .store
        .request_restore(&file_name)
        .map_err(CommandError::from)?;
    tracing::info!(file = %file_name, "restauration programmee, redemarrage");
    app.restart()
}
