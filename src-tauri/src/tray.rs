//! Icone systeme (M3-3) : Ouvrir, Pause/Reprendre l'import, bascule "garder
//! actif en arriere-plan a la fermeture", Quitter. Tant que cette bascule
//! est activee (par defaut, decision Frederic 29/09), fermer la fenetre
//! principale la masque au lieu de quitter l'app (le watcher continue).

use gr_store::Store;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent, Wry};

use crate::command_error::CommandError;
use crate::import::ImportState;
use crate::ui_language::{self, UiLanguage};
use crate::watch::{self, WatcherRunState, WatcherState};

const CLOSE_TO_TRAY_SETTING_KEY: &str = "close_to_tray";
const TRAY_NOTICE_SHOWN_SETTING_KEY: &str = "tray_notice_shown";
const TRAY_ID: &str = "main";
const OPEN_ID: &str = "open";
const TOGGLE_IMPORT_ID: &str = "toggle_import";
const CLOSE_TO_TRAY_ID: &str = "close_to_tray";
const QUIT_ID: &str = "quit";

/// `true` par defaut (decision Frederic 29/09) tant que le reglage n'a
/// jamais ete ecrit.
fn is_close_to_tray_enabled(store: &Store) -> bool {
    store
        .get_setting(CLOSE_TO_TRAY_SETTING_KEY)
        .ok()
        .flatten()
        .is_none_or(|v| v == "true")
}

/// `false` par defaut : le petit mot d'explication (idée backlog du 29/09,
/// suite au retour de Frédéric comme quoi rien n'indique que l'app tourne
/// encore) n'a jamais ete acquitte.
fn is_tray_notice_shown(store: &Store) -> bool {
    store
        .get_setting(TRAY_NOTICE_SHOWN_SETTING_KEY)
        .ok()
        .flatten()
        .is_some_and(|v| v == "true")
}

/// Acquitte le mot d'explication affiche au premier masquage (M3-3,
/// composant React `TrayFirstHideNotice`) : ne sera plus jamais reaffiche.
///
/// # Errors
/// Renvoie une erreur si l'ecriture SQLite echoue.
#[tauri::command(async)]
pub fn mark_tray_notice_shown(state: State<'_, ImportState>) -> Result<(), CommandError> {
    state
        .store
        .set_setting(TRAY_NOTICE_SHOWN_SETTING_KEY, "true")
        .map_err(CommandError::from)
}

/// Libelles du menu natif de la zone de notification (M8-3 : hors i18next,
/// donc traduits ici, dans la langue choisie par l'utilisateur).
struct TrayLabels {
    open: &'static str,
    pause_import: &'static str,
    resume_import: &'static str,
    import_idle: &'static str,
    close_to_tray: &'static str,
    quit: &'static str,
}

fn tray_labels(language: UiLanguage) -> TrayLabels {
    match language {
        UiLanguage::Fr => TrayLabels {
            open: "Ouvrir",
            pause_import: "Mettre l'import en pause",
            resume_import: "Reprendre l'import",
            import_idle: "Import inactif",
            close_to_tray: "Garder actif en arrière-plan à la fermeture",
            quit: "Quitter",
        },
        UiLanguage::En => TrayLabels {
            open: "Open",
            pause_import: "Pause import",
            resume_import: "Resume import",
            import_idle: "Import idle",
            close_to_tray: "Keep running in the background when closed",
            quit: "Quit",
        },
    }
}

fn build_menu(
    app: &AppHandle,
    run_state: WatcherRunState,
    close_to_tray: bool,
) -> tauri::Result<Menu<Wry>> {
    let labels = tray_labels(ui_language::current(&app.state::<ImportState>().store));
    let open = MenuItem::with_id(app, OPEN_ID, labels.open, true, None::<&str>)?;
    let (toggle_label, toggle_enabled) = match run_state {
        WatcherRunState::Active => (labels.pause_import, true),
        WatcherRunState::Paused => (labels.resume_import, true),
        WatcherRunState::Idle => (labels.import_idle, false),
    };
    let toggle_import = MenuItem::with_id(
        app,
        TOGGLE_IMPORT_ID,
        toggle_label,
        toggle_enabled,
        None::<&str>,
    )?;
    let close_to_tray_item = CheckMenuItem::with_id(
        app,
        CLOSE_TO_TRAY_ID,
        labels.close_to_tray,
        true,
        close_to_tray,
        None::<&str>,
    )?;
    let quit = MenuItem::with_id(app, QUIT_ID, labels.quit, true, None::<&str>)?;

    Menu::with_items(
        app,
        &[
            &open,
            &toggle_import,
            &PredefinedMenuItem::separator(app)?,
            &close_to_tray_item,
            &PredefinedMenuItem::separator(app)?,
            &quit,
        ],
    )
}

/// Cree l'icone systeme et branche l'interception de fermeture de la
/// fenetre principale. Appelee une fois au demarrage de l'app, une fois
/// `ImportState`/`WatcherState` geres par Tauri.
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    let watcher_state = app.state::<WatcherState>();
    let import_state = app.state::<ImportState>();
    let close_to_tray = is_close_to_tray_enabled(&import_state.store);
    let menu = build_menu(app, watcher_state.run_state(), close_to_tray)?;

    let mut builder = TrayIconBuilder::with_id(TRAY_ID).menu(&menu);
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder
        .on_menu_event(|app, event| match event.id.as_ref() {
            OPEN_ID => show_main_window(app),
            TOGGLE_IMPORT_ID => handle_toggle_import(app),
            CLOSE_TO_TRAY_ID => handle_toggle_close_to_tray(app),
            QUIT_ID => {
                // M9-15 : fenetre encore affichee au moment de quitter.
                crate::window_state::save_main_window(app, &app.state::<ImportState>().store);
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    if let Some(window) = app.get_webview_window("main") {
        let app_handle = app.clone();
        window.on_window_event(move |event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let import_state = app_handle.state::<ImportState>();
                // M9-15 : taille, position et etat agrandi, avant de masquer
                // ou de fermer la fenetre.
                crate::window_state::save_main_window(&app_handle, &import_state.store);
                if is_close_to_tray_enabled(&import_state.store) {
                    api.prevent_close();
                    if is_tray_notice_shown(&import_state.store) {
                        if let Some(window) = app_handle.get_webview_window("main") {
                            let _ = window.hide();
                        }
                    } else {
                        // Premier masquage : la fenetre reste visible, c'est
                        // `TrayFirstHideNotice` (React) qui la masquera une
                        // fois le mot d'explication acquitte par l'utilisateur
                        // (mark_tray_notice_shown), pour respecter R-I18N
                        // (pas de texte natif en dur hors du systeme i18next).
                        let _ = app_handle.emit("tray://first-hide-notice", ());
                    }
                }
            }
        });
    }

    Ok(())
}

fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.show();
        let _ = window.set_focus();
    }
}

fn handle_toggle_import(app: &AppHandle) {
    let watcher_state = app.state::<WatcherState>();
    let import_state = app.state::<ImportState>();
    // M8-1 : meme reglage persistant que Parametres › Import.
    let enabled = match watcher_state.run_state() {
        WatcherRunState::Active => false,
        WatcherRunState::Paused => true,
        WatcherRunState::Idle => return,
    };
    let _ = import_state.store.set_setting(
        crate::app_settings::REALTIME_IMPORT_KEY,
        if enabled { "true" } else { "false" },
    );
    watch::apply_realtime_import(app, &import_state.store, &watcher_state, enabled);
    refresh_menu(app);
}

fn handle_toggle_close_to_tray(app: &AppHandle) {
    let import_state = app.state::<ImportState>();
    let currently_enabled = is_close_to_tray_enabled(&import_state.store);
    let next = if currently_enabled { "false" } else { "true" };
    let _ = import_state
        .store
        .set_setting(CLOSE_TO_TRAY_SETTING_KEY, next);
    refresh_menu(app);
}

pub(crate) fn refresh_menu(app: &AppHandle) {
    let watcher_state = app.state::<WatcherState>();
    let import_state = app.state::<ImportState>();
    let close_to_tray = is_close_to_tray_enabled(&import_state.store);
    let Ok(menu) = build_menu(app, watcher_state.run_state(), close_to_tray) else {
        return;
    };
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_menu(Some(menu));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tray_menu_is_translated_in_both_languages() {
        let fr = tray_labels(UiLanguage::Fr);
        let en = tray_labels(UiLanguage::En);
        assert_eq!(fr.quit, "Quitter");
        assert_eq!(en.quit, "Quit");
        for (fr_label, en_label) in [
            (fr.open, en.open),
            (fr.pause_import, en.pause_import),
            (fr.resume_import, en.resume_import),
            (fr.import_idle, en.import_idle),
            (fr.close_to_tray, en.close_to_tray),
        ] {
            assert_ne!(fr_label, en_label);
        }
    }
}
