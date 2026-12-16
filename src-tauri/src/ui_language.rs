//! Langue de l'interface (M8-3, PRD §17.5, D14) : choisie dans la barre de
//! l'application, persistee dans `settings.ui_language` et rechargee au
//! demarrage. Le menu de la zone de notification (texte natif, hors
//! i18next) suit la meme langue.

use gr_store::Store;
use tauri::{AppHandle, State};

use crate::import::ImportState;

const UI_LANGUAGE_SETTING_KEY: &str = "ui_language";

/// Code d'erreur renvoye pour une langue non prise en charge (traduit cote UI).
pub const UNSUPPORTED_LANGUAGE: &str = "unsupported_language";

/// Langues de l'interface (D14).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UiLanguage {
    Fr,
    En,
}

impl UiLanguage {
    /// Code i18next (`fr`, `en`).
    #[must_use]
    pub fn code(self) -> &'static str {
        match self {
            UiLanguage::Fr => "fr",
            UiLanguage::En => "en",
        }
    }

    /// `None` si le code n'est pas une langue prise en charge.
    #[must_use]
    pub fn parse(code: &str) -> Option<Self> {
        match code.trim() {
            "fr" => Some(UiLanguage::Fr),
            "en" => Some(UiLanguage::En),
            _ => None,
        }
    }
}

/// Langue enregistree, francais par defaut (utilisateurs francophones, PRD §1).
#[must_use]
pub fn current(store: &Store) -> UiLanguage {
    store
        .get_setting(UI_LANGUAGE_SETTING_KEY)
        .ok()
        .flatten()
        .and_then(|code| UiLanguage::parse(&code))
        .unwrap_or(UiLanguage::Fr)
}

/// Langue enregistree (`fr` ou `en`).
#[tauri::command(async)]
pub fn get_ui_language(state: State<'_, ImportState>) -> String {
    current(&state.store).code().to_string()
}

/// Enregistre la langue de l'interface et met a jour le menu de la zone de
/// notification.
#[tauri::command(async)]
pub fn set_ui_language(
    app: AppHandle,
    state: State<'_, ImportState>,
    language: String,
) -> Result<(), String> {
    let language = UiLanguage::parse(&language).ok_or(UNSUPPORTED_LANGUAGE)?;
    state
        .store
        .set_setting(UI_LANGUAGE_SETTING_KEY, language.code())
        .map_err(|e| e.to_string())?;
    crate::tray::refresh_menu(&app);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_french_and_english_are_supported() {
        assert_eq!(UiLanguage::parse("fr"), Some(UiLanguage::Fr));
        assert_eq!(UiLanguage::parse(" en "), Some(UiLanguage::En));
        assert_eq!(UiLanguage::parse("de"), None);
        assert_eq!(UiLanguage::En.code(), "en");
    }

    #[test]
    fn the_language_defaults_to_french_and_is_persisted() {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("store");
        assert_eq!(current(&store), UiLanguage::Fr);
        store
            .set_setting(UI_LANGUAGE_SETTING_KEY, "en")
            .expect("write setting");
        assert_eq!(current(&store), UiLanguage::En);
    }
}
