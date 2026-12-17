//! Reglages de l'ecran Parametres (M8-1, PRD §13.9) : import temps reel,
//! fermeture vers la zone de notification, seuils de stats, calcul des
//! resultats et planification des sauvegardes. Un seul payload pour l'UI,
//! une commande de mise a jour par cle, avec validation et effets immediats.

use std::sync::Arc;

use gr_analytics::{ResultsOptions, TicketValuation};
use gr_store::{Store, DEFAULT_BACKUP_DAY, DEFAULT_BACKUP_HOUR, DEFAULT_BACKUP_RETENTION};
use serde::Serialize;
use tauri::{AppHandle, State};
use ts_rs::TS;

use crate::command_error::{CommandError, ErrorCode};
use crate::import::ImportState;
use crate::watch::{self, WatcherState};

pub(crate) const REALTIME_IMPORT_KEY: &str = "realtime_import";
pub(crate) const CLOSE_TO_TRAY_KEY: &str = "close_to_tray";
const SESSION_GAP_KEY: &str = "session_gap_minutes";
const MIN_SAMPLE_SIZE_KEY: &str = "min_sample_size";
const MIN_RESULTS_SAMPLE_KEY: &str = "min_results_sample";
const TICKET_VALUATION_KEY: &str = "ticket_valuation";
const FINAL_TABLE_SEATS_KEY: &str = "final_table_seats";
const BACKUP_RETENTION_KEY: &str = "backup_retention";
const BACKUP_DAY_KEY: &str = "backup_day";
const BACKUP_HOUR_KEY: &str = "backup_hour";

const DEFAULT_SESSION_GAP_MINUTES: i64 = 30;
const DEFAULT_MIN_SAMPLE_SIZE: i64 = 30;
/// M9-7 : seuil d'echantillon des resultats, en tournois.
const DEFAULT_MIN_RESULTS_SAMPLE: i64 = 30;
const DEFAULT_FINAL_TABLE_SEATS: i64 = 9;

/// Reglages affiches dans Parametres.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
pub struct AppSettingsPayload {
    pub realtime_import: bool,
    pub close_to_tray: bool,
    #[ts(type = "number")]
    pub session_gap_minutes: i64,
    #[ts(type = "number")]
    pub min_sample_size: i64,
    /// Nombre de tournois sous lequel ROI, ITM, €/h, place moyenne et % de
    /// tables finales sont grises (M9-7).
    #[ts(type = "number")]
    pub min_results_sample: i64,
    /// `face` (valeur faciale) | `zero`.
    pub ticket_valuation: String,
    #[ts(type = "number")]
    pub final_table_seats: i64,
    #[ts(type = "number")]
    pub backup_retention: i64,
    #[ts(type = "number")]
    pub backup_day: i64,
    #[ts(type = "number")]
    pub backup_hour: i64,
}

fn read_bool(store: &Store, key: &str, default: bool) -> bool {
    store
        .get_setting(key)
        .ok()
        .flatten()
        .map_or(default, |v| v.trim_matches('"') == "true")
}

fn read_int(store: &Store, key: &str, default: i64, range: (i64, i64)) -> i64 {
    store
        .get_setting(key)
        .ok()
        .flatten()
        .and_then(|v| v.trim_matches('"').parse::<i64>().ok())
        .filter(|v| (range.0..=range.1).contains(v))
        .unwrap_or(default)
}

/// Bornes acceptees pour chaque reglage entier.
fn int_range(key: &str) -> Option<(i64, i64)> {
    match key {
        SESSION_GAP_KEY => Some((5, 600)),
        MIN_SAMPLE_SIZE_KEY | MIN_RESULTS_SAMPLE_KEY => Some((1, 10_000)),
        FINAL_TABLE_SEATS_KEY => Some((2, 10)),
        BACKUP_RETENTION_KEY => Some((1, 50)),
        BACKUP_DAY_KEY => Some((1, 28)),
        BACKUP_HOUR_KEY => Some((0, 23)),
        _ => None,
    }
}

fn read_int_setting(store: &Store, key: &str, default: i64) -> i64 {
    let range = int_range(key).unwrap_or((i64::MIN, i64::MAX));
    read_int(store, key, default, range)
}

/// L'import temps reel est-il active ? (oui par defaut)
#[must_use]
pub fn realtime_import_enabled(store: &Store) -> bool {
    read_bool(store, REALTIME_IMPORT_KEY, true)
}

/// Reglages courants, valeurs par defaut pour ceux jamais enregistres.
#[must_use]
pub fn read(store: &Store) -> AppSettingsPayload {
    let backup_retention = i64::try_from(DEFAULT_BACKUP_RETENTION).unwrap_or(4);
    AppSettingsPayload {
        realtime_import: realtime_import_enabled(store),
        close_to_tray: read_bool(store, CLOSE_TO_TRAY_KEY, true),
        session_gap_minutes: read_int_setting(store, SESSION_GAP_KEY, DEFAULT_SESSION_GAP_MINUTES),
        min_sample_size: read_int_setting(store, MIN_SAMPLE_SIZE_KEY, DEFAULT_MIN_SAMPLE_SIZE),
        min_results_sample: read_int_setting(
            store,
            MIN_RESULTS_SAMPLE_KEY,
            DEFAULT_MIN_RESULTS_SAMPLE,
        ),
        ticket_valuation: match store.get_setting(TICKET_VALUATION_KEY).ok().flatten() {
            Some(v) if v.trim_matches('"') == "zero" => "zero".to_string(),
            _ => "face".to_string(),
        },
        final_table_seats: read_int_setting(
            store,
            FINAL_TABLE_SEATS_KEY,
            DEFAULT_FINAL_TABLE_SEATS,
        ),
        backup_retention: read_int_setting(store, BACKUP_RETENTION_KEY, backup_retention),
        backup_day: read_int_setting(store, BACKUP_DAY_KEY, DEFAULT_BACKUP_DAY),
        backup_hour: read_int_setting(store, BACKUP_HOUR_KEY, DEFAULT_BACKUP_HOUR),
    }
}

/// Options de calcul des resultats (valorisation des tickets, taille de la
/// table finale) issues des reglages.
#[must_use]
pub fn results_options(store: &Store) -> ResultsOptions {
    let settings = read(store);
    ResultsOptions {
        valuation: if settings.ticket_valuation == "zero" {
            TicketValuation::Zero
        } else {
            TicketValuation::FaceValue
        },
        final_table_seats: settings.final_table_seats,
    }
}

/// Valide `value` pour `key` et renvoie la forme a enregistrer.
fn validate(key: &str, value: &str) -> Option<String> {
    let value = value.trim();
    match key {
        REALTIME_IMPORT_KEY | CLOSE_TO_TRAY_KEY => {
            matches!(value, "true" | "false").then(|| value.to_string())
        }
        TICKET_VALUATION_KEY => matches!(value, "face" | "zero").then(|| value.to_string()),
        _ => {
            let (min, max) = int_range(key)?;
            let n = value.parse::<i64>().ok()?;
            (min..=max).contains(&n).then(|| n.to_string())
        }
    }
}

/// Reglages affiches dans Parametres.
#[tauri::command(async)]
pub fn get_app_settings(state: State<'_, ImportState>) -> AppSettingsPayload {
    read(&state.store)
}

/// Enregistre un reglage (valeur validee) et applique son effet immediat :
/// demarrage/arret de l'import temps reel, menu de la zone de
/// notification, recalcul des sessions. Renvoie les reglages a jour.
#[tauri::command(async)]
pub fn update_app_setting(
    app: AppHandle,
    state: State<'_, ImportState>,
    watcher_state: State<'_, WatcherState>,
    key: String,
    value: String,
) -> Result<AppSettingsPayload, CommandError> {
    let stored = validate(&key, &value)
        .ok_or_else(|| CommandError::new(ErrorCode::InvalidSetting).with("key", key.as_str()))?;
    let store: &Arc<Store> = &state.store;
    store
        .set_setting(&key, &stored)
        .map_err(CommandError::from)?;
    match key.as_str() {
        REALTIME_IMPORT_KEY => {
            watch::apply_realtime_import(&app, store, &watcher_state, stored == "true");
            crate::tray::refresh_menu(&app);
        }
        CLOSE_TO_TRAY_KEY => crate::tray::refresh_menu(&app),
        SESSION_GAP_KEY => {
            store
                .recompute_hero_sessions()
                .map_err(CommandError::from)?;
        }
        _ => {}
    }
    tracing::info!(key = %key, "reglage modifie");
    Ok(read(store))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open_store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("store");
        (dir, store)
    }

    #[test]
    fn defaults_apply_until_a_setting_is_saved() {
        let (_dir, store) = open_store();
        let settings = read(&store);
        assert!(settings.realtime_import);
        assert!(settings.close_to_tray);
        assert_eq!(settings.session_gap_minutes, 30);
        assert_eq!(settings.min_sample_size, 30);
        assert_eq!(settings.min_results_sample, 30);
        assert_eq!(settings.ticket_valuation, "face");
        assert_eq!(settings.final_table_seats, 9);
        assert_eq!(settings.backup_retention, 4);
        assert_eq!((settings.backup_day, settings.backup_hour), (1, 12));
        assert_eq!(results_options(&store), ResultsOptions::default());
    }

    #[test]
    fn values_are_validated_against_their_bounds() {
        assert_eq!(
            validate(FINAL_TABLE_SEATS_KEY, " 6 "),
            Some("6".to_string())
        );
        assert_eq!(validate(FINAL_TABLE_SEATS_KEY, "11"), None);
        assert_eq!(validate(BACKUP_DAY_KEY, "29"), None);
        assert_eq!(
            validate(MIN_RESULTS_SAMPLE_KEY, "50"),
            Some("50".to_string())
        );
        assert_eq!(validate(MIN_RESULTS_SAMPLE_KEY, "0"), None);
        assert_eq!(validate(BACKUP_HOUR_KEY, "23"), Some("23".to_string()));
        assert_eq!(
            validate(TICKET_VALUATION_KEY, "zero"),
            Some("zero".to_string())
        );
        assert_eq!(validate(TICKET_VALUATION_KEY, "half"), None);
        assert_eq!(validate(REALTIME_IMPORT_KEY, "yes"), None);
        assert_eq!(validate("unknown_key", "1"), None);
    }

    #[test]
    fn saved_settings_drive_the_results_options() {
        let (_dir, store) = open_store();
        store
            .set_setting(TICKET_VALUATION_KEY, "zero")
            .expect("save");
        store.set_setting(FINAL_TABLE_SEATS_KEY, "6").expect("save");
        assert_eq!(
            results_options(&store),
            ResultsOptions {
                valuation: TicketValuation::Zero,
                final_table_seats: 6
            }
        );
    }

    #[test]
    fn a_stored_value_out_of_bounds_falls_back_to_the_default() {
        let (_dir, store) = open_store();
        store.set_setting(BACKUP_DAY_KEY, "31").expect("save");
        assert_eq!(read(&store).backup_day, 1);
    }
}
