mod analytics_duckdb;
mod app_settings;
mod backups;
#[cfg(test)]
mod bindings_gen;
mod command_error;
mod filters;
mod hands;
mod hero_profiles;
mod home;
mod import;
mod import_errors;
mod logs;
mod maintenance;
mod priority;
mod replayer;
mod reports;
mod results;
mod setup;
mod status;
mod tournaments;
mod tray;
mod ui_language;
mod watch;
mod window_state;

use std::sync::Arc;

use analytics_duckdb::AnalyticsSyncState;
use import::ImportState;
use tauri::Manager;
use watch::WatcherState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let exe_dir = std::env::current_exe()
                .ok()
                .and_then(|exe| exe.parent().map(std::path::Path::to_path_buf))
                .unwrap_or_else(|| std::path::PathBuf::from("."));
            let data_dir = gr_store::resolve_data_dir(&exe_dir);

            let log_guard = logs::init(&data_dir)?;
            app.manage(log_guard);
            tracing::info!(
                version = env!("CARGO_PKG_VERSION"),
                data_dir = %data_dir.display(),
                "demarrage de Graphite"
            );

            // M8-2 : une restauration demandee depuis les Parametres est
            // appliquee ici, avant d'ouvrir la base.
            match gr_store::apply_pending_restore(&data_dir, gr_store::DB_FILE_NAME, now_ms()) {
                Ok(Some(kept)) => tracing::info!(
                    previous = %kept.display(),
                    "sauvegarde restauree, ancienne base conservee"
                ),
                Ok(None) => {}
                Err(e) => {
                    tracing::error!("echec de la restauration, base courante conservee : {e}")
                }
            }
            let store = Arc::new(gr_store::Store::open(&data_dir)?);
            // M9-15 : la fenetre, creee invisible, prend sa taille memorisee
            // (ou la moitie de l'ecran au premier lancement) avant d'apparaitre.
            window_state::place_main_window(app.handle(), &store);
            // PRD §8.5 / BACKLOG M2-6 : un tournoi encore PROVISIONAL sans
            // nouvelle main depuis 24h passe INCOMPLETE, a chaque demarrage.
            store.mark_stale_provisional_tournaments_incomplete(now_ms(), 24)?;

            // Rattrapages des colonnes hand_players calculees apres l'import
            // initial des mains reelles (net_chips M6-3, hand_class M7-7,
            // stats de siege M4-3/M4-4/M5-4 trouvees le 30/09). M8-0 : un
            // seul thread de fond, l'un apres l'autre, par lots qui ne
            // tiennent le mutex du writer que le temps d'ecrire (la fenetre
            // ne gele plus) ; sans effet une fois chaque passe terminee.
            {
                let store = Arc::clone(&store);
                let app_handle = app.handle().clone();
                std::thread::spawn(move || {
                    run_startup_backfills(&store);
                    // M9-2 : erreurs Omaha consignees avant que l'import ne
                    // les ignore, avant le reparse pour ne pas les relire.
                    ignore_out_of_scope_import_errors(&store);
                    // M9-0 : erreurs d'import d'un parser plus ancien, apres les
                    // rattrapages pour que les mains reprises soient completes.
                    if reparse_stale_import_errors(&store) {
                        if let Some(sync) = app_handle.try_state::<AnalyticsSyncState>() {
                            sync.notify();
                        }
                    }
                });
            }

            // M8-2 : sauvegarde mensuelle (le 1er a 12:00 Paris, ou au
            // premier lancement suivant).
            backups::start_scheduler(app.handle().clone(), Arc::clone(&store));

            app.manage(ImportState {
                store: Arc::clone(&store),
                cancel: gr_ingest::CancelToken::new(),
                running: std::sync::atomic::AtomicBool::new(false),
            });

            // M7-6 : synchronisation DuckDB debattue (5 s, PRD §7.3 point 8) —
            // gere quel que soit le build (`AnalyticsSyncState::notify` est un
            // no-op sans la feature `analytics-duckdb`, ADR-004).
            app.manage(AnalyticsSyncState::start(Arc::clone(&store), &data_dir));

            let watcher_state = WatcherState::default();
            watch::start_from_persisted_roots(app.handle(), &store, &watcher_state);
            app.manage(watcher_state);

            // PRD §6.2 : ne jamais concurrencer le client Winamax pour le
            // CPU sur cette machine faible (M3-3).
            priority::set_below_normal();
            tray::setup(app.handle())?;

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            import::import_paths,
            import::cancel_import,
            import::is_import_running,
            import_errors::count_import_errors,
            import_errors::list_import_error_groups,
            import_errors::list_import_errors_in_group,
            import_errors::reparse_import_error_group,
            import_errors::ignore_import_error_group,
            import_errors::reparse_import_error_cmd,
            import_errors::ignore_import_error,
            setup::detect_winamax_accounts,
            setup::create_hero_profile_and_accounts,
            setup::is_first_launch_complete,
            setup::mark_first_launch_complete,
            watch::set_watched_roots,
            watch::get_watched_roots,
            watch::folder_exists,
            status::get_status_snapshot,
            tray::mark_tray_notice_shown,
            hero_profiles::list_hero_profiles_cmd,
            hero_profiles::get_active_hero_profile_id,
            hero_profiles::set_active_hero_profile_id,
            hero_profiles::create_hero_profile_cmd,
            hero_profiles::rename_hero_profile_cmd,
            hero_profiles::add_hero_pseudo_cmd,
            hero_profiles::remove_hero_pseudo_cmd,
            home::get_home_snapshot,
            results::get_results_snapshot,
            tournaments::get_tournaments_list,
            tournaments::get_tournament_detail,
            hands::get_hands_count,
            hands::get_hands_page,
            hands::list_tags,
            hands::tag_hands,
            filters::get_filter_state,
            filters::set_filter_state,
            filters::get_filter_presets,
            filters::set_filter_presets,
            reports::get_preflop_by_position_report,
            reports::get_oshove_by_depth_and_position_report,
            reports::get_postflop_cbet_report,
            reports::get_bb_defense_by_depth_report,
            reports::get_starting_hands_grid_report,
            replayer::get_hand_replay,
            analytics_duckdb::reconstruct_analytics_index,
            backups::list_backups,
            backups::backup_now,
            backups::restore_backup,
            ui_language::get_ui_language,
            ui_language::set_ui_language,
            app_settings::get_app_settings,
            app_settings::update_app_setting,
            maintenance::get_maintenance_info,
            maintenance::vacuum_database,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Rattrapages de demarrage (M8-0), l'un apres l'autre dans le thread
/// appelant. Les mains non retraitables sont journalisees en nombre
/// seulement, jamais leur contenu (R-PRIVACY).
fn run_startup_backfills(store: &gr_store::Store) {
    type Backfill = fn(&gr_store::Store) -> Result<gr_store::BackfillReport, gr_store::StoreError>;
    let backfills: [(&str, Backfill); 5] = [
        ("net_chips", gr_store::Store::backfill_net_chips),
        ("hand_class", gr_store::Store::backfill_hand_class),
        ("seat_stats", gr_store::Store::backfill_seat_stats),
        (
            "seat_stats_recompute_m4_8",
            gr_store::Store::recompute_seat_stats_after_m4_8,
        ),
        (
            "seat_stats_recompute_m9_3",
            gr_store::Store::recompute_seat_stats_after_m9_3,
        ),
    ];
    for (name, backfill) in backfills {
        match backfill(store) {
            Ok(report) => {
                if report.processed > 0 {
                    tracing::info!(
                        "rattrapage {name} : {} main(s) recalculee(s)",
                        report.processed
                    );
                }
                if report.skipped > 0 {
                    tracing::warn!(
                        "rattrapage {name} : {} main(s) non retraitable(s)",
                        report.skipped
                    );
                }
            }
            Err(e) => tracing::warn!("echec du rattrapage {name} : {e}"),
        }
    }
}

/// Rattrapage unique des erreurs d'import hors perimetre (M9-2, Omaha).
/// Journalise un nombre seulement (R-PRIVACY).
fn ignore_out_of_scope_import_errors(store: &gr_store::Store) {
    match gr_ingest::ignore_out_of_scope_import_errors(store) {
        Ok(0) => {}
        Ok(n) => tracing::info!("{n} erreur(s) d'import hors perimetre (Omaha) ignoree(s)"),
        Err(e) => tracing::warn!("echec du rattrapage des erreurs hors perimetre : {e}"),
    }
}

/// Reparse au demarrage des erreurs d'import enregistrees par un parser plus
/// ancien (M9-0). Journalise des nombres seulement (R-PRIVACY). Renvoie
/// `true` si des mains ont ete ajoutees.
fn reparse_stale_import_errors(store: &gr_store::Store) -> bool {
    match gr_ingest::reparse_stale_import_errors(store) {
        Ok(report) => {
            if report.resolved > 0 || report.still_failing > 0 {
                tracing::info!(
                    "reparse des erreurs d'import : {} resolue(s), {} toujours en echec",
                    report.resolved,
                    report.still_failing
                );
            }
            report.resolved > 0
        }
        Err(e) => {
            tracing::warn!("echec du reparse des erreurs d'import : {e}");
            false
        }
    }
}

pub(crate) fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0)
}

#[cfg(test)]
mod command_threading_tests {
    /// M8-0 (16/12) : une commande Tauri synchrone s'execute sur le thread
    /// de la fenetre ; une attente de verrou ou un calcul long (import en
    /// masse, rapport, rattrapage) y fige toute l'interface et empeche
    /// meme `cancel_import` de s'executer. Toute commande doit donc etre
    /// `#[tauri::command(async)]` (ou une `async fn`).
    #[test]
    fn no_tauri_command_runs_on_the_window_thread() {
        let src_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut offenders = Vec::new();
        for entry in std::fs::read_dir(&src_dir).expect("src dir should be readable") {
            let path = entry.expect("dir entry").path();
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("source should be readable");
            let lines: Vec<&str> = text.lines().collect();
            for (i, line) in lines.iter().enumerate() {
                let attr = line.trim();
                if !attr.starts_with("#[tauri::command") || attr == "#[tauri::command(async)]" {
                    continue;
                }
                let next_is_async_fn = lines.get(i + 1).is_some_and(|l| l.contains("async fn "));
                if !next_is_async_fn {
                    offenders.push(format!("{}:{}", path.display(), i + 1));
                }
            }
        }
        assert!(
            offenders.is_empty(),
            "commandes Tauri synchrones (thread de la fenetre) : {offenders:?}"
        );
    }
}
