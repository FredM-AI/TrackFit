//! Taille et position de la fenetre principale (M9-15) : plus grande au
//! premier lancement, memorisee ensuite dans la table `settings` (pas de
//! `tauri-plugin-window-state`, qui ecrit dans `%APPDATA%` et casserait le
//! mode portable, ADR-007).
//!
//! Toutes les coordonnees sont en pixels physiques : position exterieure
//! (bord de la fenetre) et taille interieure (zone cliente), les deux valeurs
//! que Tauri lit et applique de facon symetrique.

use gr_store::Store;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

const WINDOW_GEOMETRY_KEY: &str = "window_geometry";
const MAIN_WINDOW: &str = "main";

/// Taille minimale de la fenetre, en pixels logiques (aussi `minWidth`/
/// `minHeight` de `tauri.conf.json`).
pub const MIN_WIDTH: f64 = 1024.0;
pub const MIN_HEIGHT: f64 = 700.0;

/// Part de la surface de l'ecran occupee au premier lancement.
const INITIAL_AREA_SHARE: f64 = 0.5;

/// Bande du haut de la fenetre (barre de titre) qui doit rester visible
/// pour que la position enregistree soit reutilisee, en pixels physiques.
const TITLE_STRIP_HEIGHT: i64 = 30;
const MIN_VISIBLE_WIDTH: i64 = 100;

/// Geometrie enregistree de la fenetre principale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowGeometry {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub maximized: bool,
}

/// Zone de travail d'un ecran (hors barre des taches), en pixels physiques,
/// et son facteur d'echelle (1,0 a 100 %, 1,76 a 176 %).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WorkArea {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
    pub scale: f64,
}

impl WorkArea {
    fn from_monitor(monitor: &Monitor) -> Self {
        let area = monitor.work_area();
        Self {
            x: area.position.x,
            y: area.position.y,
            width: area.size.width,
            height: area.size.height,
            scale: monitor.scale_factor(),
        }
    }

    /// Taille minimale en pixels physiques sur cet ecran, sans depasser
    /// l'ecran lui-meme.
    fn min_size(&self) -> (u32, u32) {
        (
            physical(MIN_WIDTH * self.scale).min(self.width),
            physical(MIN_HEIGHT * self.scale).min(self.height),
        )
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn physical(value: f64) -> u32 {
    value.round().max(0.0) as u32
}

/// Fenetre centree dans `area`.
fn centered(area: WorkArea, width: u32, height: u32, maximized: bool) -> WindowGeometry {
    let x = i64::from(area.x) + (i64::from(area.width) - i64::from(width)) / 2;
    let y = i64::from(area.y) + (i64::from(area.height) - i64::from(height)) / 2;
    WindowGeometry {
        x: i32::try_from(x).unwrap_or(area.x),
        y: i32::try_from(y).unwrap_or(area.y),
        width,
        height,
        maximized,
    }
}

/// Premier lancement : la moitie de la surface de l'ecran (chaque cote a
/// ~71 %), centree, jamais sous la taille minimale ni au-dela de l'ecran.
#[must_use]
pub fn initial_geometry(area: WorkArea) -> WindowGeometry {
    let ratio = INITIAL_AREA_SHARE.sqrt();
    let (min_width, min_height) = area.min_size();
    let width = physical(f64::from(area.width) * ratio).clamp(min_width, area.width);
    let height = physical(f64::from(area.height) * ratio).clamp(min_height, area.height);
    centered(area, width, height, false)
}

/// Vrai si la barre de titre de `geometry` est assez visible sur un ecran
/// pour qu'on puisse attraper la fenetre.
fn title_bar_visible(geometry: &WindowGeometry, area: &WorkArea) -> bool {
    let left = i64::from(geometry.x).max(i64::from(area.x));
    let right = (i64::from(geometry.x) + i64::from(geometry.width))
        .min(i64::from(area.x) + i64::from(area.width));
    let top = i64::from(geometry.y).max(i64::from(area.y));
    let bottom = (i64::from(geometry.y) + TITLE_STRIP_HEIGHT)
        .min(i64::from(area.y) + i64::from(area.height));
    right - left >= MIN_VISIBLE_WIDTH && bottom - top >= TITLE_STRIP_HEIGHT / 2
}

/// Geometrie a appliquer a l'ouverture : celle enregistree si sa barre de
/// titre est visible sur un des ecrans actuels (taille bornee a cet ecran),
/// sinon une fenetre centree sur l'ecran principal (taille du premier
/// lancement, etat agrandi conserve).
#[must_use]
pub fn restore_geometry(
    saved: Option<WindowGeometry>,
    monitors: &[WorkArea],
    primary: WorkArea,
) -> WindowGeometry {
    let Some(saved) = saved else {
        return initial_geometry(primary);
    };
    match monitors.iter().find(|area| title_bar_visible(&saved, area)) {
        Some(area) => {
            let (min_width, min_height) = area.min_size();
            WindowGeometry {
                width: saved.width.clamp(min_width, area.width.max(min_width)),
                height: saved.height.clamp(min_height, area.height.max(min_height)),
                ..saved
            }
        }
        None => WindowGeometry {
            maximized: saved.maximized,
            ..initial_geometry(primary)
        },
    }
}

fn load_saved(store: &Store) -> Option<WindowGeometry> {
    let json = store.get_setting(WINDOW_GEOMETRY_KEY).ok().flatten()?;
    serde_json::from_str(&json).ok()
}

/// Place la fenetre principale (creee invisible, `tauri.conf.json`) puis
/// l'affiche. L'affichage a lieu meme si la lecture des ecrans echoue.
pub fn place_main_window(app: &AppHandle, store: &Store) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if let Some(geometry) = target_geometry(&window, store) {
        let _ = window.set_size(PhysicalSize::new(geometry.width, geometry.height));
        let _ = window.set_position(PhysicalPosition::new(geometry.x, geometry.y));
        if geometry.maximized {
            let _ = window.maximize();
        }
    }
    let _ = window.show();
}

fn target_geometry(window: &WebviewWindow, store: &Store) -> Option<WindowGeometry> {
    let monitors: Vec<WorkArea> = window
        .available_monitors()
        .ok()?
        .iter()
        .map(WorkArea::from_monitor)
        .collect();
    let primary = window
        .primary_monitor()
        .ok()
        .flatten()
        .map(|m| WorkArea::from_monitor(&m))
        .or_else(|| monitors.first().copied())?;
    Some(restore_geometry(load_saved(store), &monitors, primary))
}

/// Enregistre la geometrie de la fenetre principale (a la fermeture, au
/// masquage et avant de quitter). Fenetre reduite : rien n'est ecrit (sa
/// position n'a pas de sens). Fenetre agrandie : la taille normale deja
/// enregistree est conservee, seul l'etat agrandi change.
pub fn save_main_window(app: &AppHandle, store: &Store) {
    let Some(window) = app.get_webview_window(MAIN_WINDOW) else {
        return;
    };
    if window.is_minimized().unwrap_or(false) || !window.is_visible().unwrap_or(false) {
        return;
    }
    let geometry = if window.is_maximized().unwrap_or(false) {
        let normal = load_saved(store).or_else(|| {
            let monitor = window.current_monitor().ok().flatten()?;
            Some(initial_geometry(WorkArea::from_monitor(&monitor)))
        });
        let Some(normal) = normal else { return };
        WindowGeometry {
            maximized: true,
            ..normal
        }
    } else {
        let (Ok(position), Ok(size)) = (window.outer_position(), window.inner_size()) else {
            return;
        };
        WindowGeometry {
            x: position.x,
            y: position.y,
            width: size.width,
            height: size.height,
            maximized: false,
        }
    };
    match serde_json::to_string(&geometry) {
        Ok(json) => {
            if let Err(e) = store.set_setting(WINDOW_GEOMETRY_KEY, &json) {
                tracing::warn!("echec de l'enregistrement de la taille de la fenetre : {e}");
            }
        }
        Err(e) => tracing::warn!("taille de la fenetre non serialisable : {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ecran 2560 x 1440 a 176 %, barre des taches de 48 px (celui de
    /// Frederic est a 100 % : voir `FULL_HD` pour le cas sans minimum).
    const HIDPI: WorkArea = WorkArea {
        x: 0,
        y: 0,
        width: 2560,
        height: 1392,
        scale: 1.76,
    };

    const FULL_HD: WorkArea = WorkArea {
        x: 0,
        y: 0,
        width: 1920,
        height: 1040,
        scale: 1.0,
    };

    #[test]
    fn first_launch_takes_half_the_screen_area_centred() {
        let g = initial_geometry(FULL_HD);
        assert_eq!((g.width, g.height), (1358, 735));
        assert_eq!((g.x, g.y), (281, 152));
        assert!(!g.maximized);
    }

    #[test]
    fn first_launch_never_goes_below_the_minimum_size() {
        // 1024 x 700 logiques a 176 % = 1802 x 1232 physiques, au-dessus de
        // la moitie de la surface sur cet ecran.
        let g = initial_geometry(HIDPI);
        assert_eq!((g.width, g.height), (1810, 1232));
        assert_eq!((g.x, g.y), (375, 80));
    }

    #[test]
    fn the_minimum_size_never_exceeds_a_small_screen() {
        let small = WorkArea {
            x: 0,
            y: 0,
            width: 1280,
            height: 680,
            scale: 1.25,
        };
        let g = initial_geometry(small);
        assert_eq!((g.width, g.height), (1280, 680));
        assert_eq!((g.x, g.y), (0, 0));
    }

    #[test]
    fn a_saved_geometry_on_screen_is_reused() {
        let saved = WindowGeometry {
            x: 100,
            y: 50,
            width: 2000,
            height: 1300,
            maximized: true,
        };
        assert_eq!(restore_geometry(Some(saved), &[HIDPI], HIDPI), saved);
    }

    #[test]
    fn a_saved_geometry_below_the_minimum_is_enlarged() {
        let saved = WindowGeometry {
            x: 100,
            y: 50,
            width: 800,
            height: 600,
            maximized: false,
        };
        let g = restore_geometry(Some(saved), &[HIDPI], HIDPI);
        assert_eq!((g.x, g.y, g.width, g.height), (100, 50, 1802, 1232));
    }

    #[test]
    fn a_saved_geometry_off_every_screen_is_centred_on_the_primary_screen() {
        // Fenetre laissee sur un second ecran debranche depuis.
        let saved = WindowGeometry {
            x: 3000,
            y: 200,
            width: 1600,
            height: 900,
            maximized: true,
        };
        let g = restore_geometry(Some(saved), &[FULL_HD], FULL_HD);
        assert_eq!(
            g,
            WindowGeometry {
                maximized: true,
                ..initial_geometry(FULL_HD)
            }
        );
    }

    #[test]
    fn a_title_bar_above_the_screen_counts_as_off_screen() {
        let saved = WindowGeometry {
            x: 100,
            y: -500,
            width: 1600,
            height: 900,
            maximized: false,
        };
        let g = restore_geometry(Some(saved), &[FULL_HD], FULL_HD);
        assert_eq!(g, initial_geometry(FULL_HD));
    }

    #[test]
    fn a_saved_geometry_on_a_second_screen_is_kept() {
        let second = WorkArea {
            x: 1920,
            y: 0,
            width: 1920,
            height: 1040,
            scale: 1.0,
        };
        let saved = WindowGeometry {
            x: 2000,
            y: 100,
            width: 1500,
            height: 800,
            maximized: false,
        };
        assert_eq!(
            restore_geometry(Some(saved), &[FULL_HD, second], FULL_HD),
            saved
        );
    }

    #[test]
    fn geometry_round_trips_through_json() {
        let g = initial_geometry(HIDPI);
        let json = serde_json::to_string(&g).unwrap();
        assert_eq!(serde_json::from_str::<WindowGeometry>(&json).unwrap(), g);
    }
}
