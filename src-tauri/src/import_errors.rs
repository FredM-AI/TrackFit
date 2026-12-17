//! Commandes IPC de l'onglet Erreurs d'import (M2-5) : lister, reparser,
//! ignorer. Consommees par l'ecran Logs depuis M8-6 (16/12). M9-2 : compteurs
//! sans la liste, groupes par fichier puis code, pages, actions de groupe.

use gr_ingest::{
    reparse_import_error, reparse_import_error_group as reparse_group, ReparseOutcome,
    ReparseReport,
};
use gr_store::{ImportErrorCount, ImportErrorGroup, ImportErrorRow};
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

/// Nombre d'erreurs par code et par statut (M9-2).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ImportErrorCountPayload {
    pub code: String,
    pub status: String,
    #[ts(type = "number")]
    pub count: i64,
}

impl From<ImportErrorCount> for ImportErrorCountPayload {
    fn from(row: ImportErrorCount) -> Self {
        Self {
            code: row.code,
            status: row.status,
            count: row.count,
        }
    }
}

/// Un groupe d'erreurs : meme fichier, meme code (M9-2).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ImportErrorGroupPayload {
    #[ts(type = "number")]
    pub file_id: i64,
    pub file_path: String,
    pub code: String,
    #[ts(type = "number")]
    pub count: i64,
    #[ts(type = "number")]
    pub last_created_at: i64,
}

impl From<ImportErrorGroup> for ImportErrorGroupPayload {
    fn from(row: ImportErrorGroup) -> Self {
        Self {
            file_id: row.file_id,
            file_path: row.file_path,
            code: row.code,
            count: row.count,
            last_created_at: row.last_created_at,
        }
    }
}

/// Bilan d'un reparse de groupe (M9-2).
#[derive(Debug, Clone, Serialize, TS)]
pub struct ReparseReportPayload {
    pub resolved: usize,
    pub still_failing: usize,
    pub ignored: usize,
}

impl From<ReparseReport> for ReparseReportPayload {
    fn from(report: ReparseReport) -> Self {
        Self {
            resolved: report.resolved,
            still_failing: report.still_failing,
            ignored: report.ignored,
        }
    }
}

/// Taille maximale d'une page d'erreurs d'un groupe.
const MAX_PAGE_SIZE: u32 = 200;

/// Compteurs de l'ecran Logs, sans la liste detaillee (M9-2).
#[tauri::command(async)]
pub fn count_import_errors(
    state: State<'_, ImportState>,
) -> Result<Vec<ImportErrorCountPayload>, CommandError> {
    state
        .store
        .count_import_errors()
        .map(|rows| {
            rows.into_iter()
                .map(ImportErrorCountPayload::from)
                .collect()
        })
        .map_err(CommandError::from)
}

/// Groupes d'erreurs par fichier puis par code (`status = None` pour tout).
#[tauri::command(async)]
pub fn list_import_error_groups(
    state: State<'_, ImportState>,
    status: Option<String>,
) -> Result<Vec<ImportErrorGroupPayload>, CommandError> {
    state
        .store
        .list_import_error_groups(status.as_deref())
        .map(|rows| {
            rows.into_iter()
                .map(ImportErrorGroupPayload::from)
                .collect()
        })
        .map_err(CommandError::from)
}

/// Une page des erreurs d'un groupe, par ordre d'id.
#[tauri::command(async)]
pub fn list_import_errors_in_group(
    state: State<'_, ImportState>,
    file_id: i64,
    code: String,
    status: Option<String>,
    offset: u32,
    limit: u32,
) -> Result<Vec<ImportErrorPayload>, CommandError> {
    state
        .store
        .list_import_errors_in_group(
            file_id,
            &code,
            status.as_deref(),
            offset as usize,
            limit.min(MAX_PAGE_SIZE) as usize,
        )
        .map(|rows| rows.into_iter().map(ImportErrorPayload::from).collect())
        .map_err(CommandError::from)
}

/// Action "Reparser le groupe" (M9-2).
#[tauri::command(async)]
pub fn reparse_import_error_group(
    state: State<'_, ImportState>,
    file_id: i64,
    code: String,
) -> Result<ReparseReportPayload, CommandError> {
    reparse_group(&state.store, file_id, &code)
        .map(ReparseReportPayload::from)
        .map_err(CommandError::from)
}

/// Action "Ignorer le groupe" (M9-2). Renvoie le nombre d'erreurs ignorees.
#[tauri::command(async)]
pub fn ignore_import_error_group(
    state: State<'_, ImportState>,
    file_id: i64,
    code: String,
) -> Result<usize, CommandError> {
    state
        .store
        .ignore_import_error_group(file_id, &code)
        .map_err(CommandError::from)
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(tag = "kind")]
pub enum ReparseOutcomePayload {
    Resolved,
    StillFailing { code: String, message: String },
    Ignored,
}

impl From<ReparseOutcome> for ReparseOutcomePayload {
    fn from(outcome: ReparseOutcome) -> Self {
        match outcome {
            ReparseOutcome::Resolved => Self::Resolved,
            ReparseOutcome::StillFailing { code, message } => Self::StillFailing { code, message },
            ReparseOutcome::Ignored => Self::Ignored,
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
