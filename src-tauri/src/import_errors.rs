//! Commandes IPC de l'onglet Erreurs d'import (M2-5) : lister, reparser,
//! ignorer. Consommees par l'ecran Logs depuis M8-6 (16/12).

use gr_ingest::{reparse_import_error, ReparseOutcome};
use gr_store::ImportErrorRow;
use serde::Serialize;
use tauri::State;
use ts_rs::TS;

use crate::command_error::CommandError;
use crate::import::ImportState;

/// Une ligne de l'onglet Erreurs d'import, telle qu'envoyee au frontend.
#[derive(Debug, Clone, Serialize, TS)]
pub struct ImportErrorPayload {
    #[ts(type = "number")]
    pub id: i64,
    pub file_path: String,
    #[ts(type = "number | null")]
    pub line_no: Option<i64>,
    pub code: String,
    pub message: String,
    pub raw_excerpt: Option<String>,
    /// `OPEN` | `RESOLVED` | `IGNORED`.
    pub status: String,
    #[ts(type = "number")]
    pub created_at: i64,
}

impl From<ImportErrorRow> for ImportErrorPayload {
    fn from(row: ImportErrorRow) -> Self {
        Self {
            id: row.id,
            file_path: row.file_path,
            line_no: row.line_no,
            code: row.code,
            message: row.message,
            raw_excerpt: row.raw_excerpt,
            status: row.status,
            created_at: row.created_at,
        }
    }
}

/// Liste les erreurs d'import (`status = None` pour tout, `Some("OPEN")`
/// pour l'onglet par defaut).
#[tauri::command(async)]
pub fn list_import_errors(
    state: State<'_, ImportState>,
    status: Option<String>,
) -> Result<Vec<ImportErrorPayload>, CommandError> {
    state
        .store
        .list_import_errors(status.as_deref())
        .map(|rows| rows.into_iter().map(ImportErrorPayload::from).collect())
        .map_err(CommandError::from)
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind")]
pub enum ReparseOutcomePayload {
    Resolved,
    StillFailing { code: String, message: String },
}

impl From<ReparseOutcome> for ReparseOutcomePayload {
    fn from(outcome: ReparseOutcome) -> Self {
        match outcome {
            ReparseOutcome::Resolved => Self::Resolved,
            ReparseOutcome::StillFailing { code, message } => Self::StillFailing { code, message },
        }
    }
}

/// Action "Reparser" : relit le texte brut conserve et retente le parsing.
#[tauri::command(async)]
pub fn reparse_import_error_cmd(
    state: State<'_, ImportState>,
    error_id: i64,
) -> Result<ReparseOutcomePayload, CommandError> {
    reparse_import_error(&state.store, error_id)
        .map(ReparseOutcomePayload::from)
        .map_err(CommandError::from)
}

/// Action "Ignorer" : marque l'erreur comme traitee sans reparser.
#[tauri::command(async)]
pub fn ignore_import_error(
    state: State<'_, ImportState>,
    error_id: i64,
) -> Result<(), CommandError> {
    state
        .store
        .set_import_error_status(error_id, "IGNORED")
        .map_err(CommandError::from)
}
