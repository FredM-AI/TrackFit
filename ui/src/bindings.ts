// Ce fichier est genere par ts-rs (M3-1). Ne pas l'editer a la main.

export type AdditionalKpisPayload = { avg_finish_position: number | null, final_table_rate: number | null, best_win_cents: number, biggest_tournament_entrants: number | null, };

export type AppSettingsPayload = { realtime_import: boolean, close_to_tray: boolean, session_gap_minutes: number, min_sample_size: number, 
/**
 * Nombre de tournois sous lequel ROI, ITM, €/h, place moyenne et % de
 * tables finales sont grises (M9-7).
 */
min_results_sample: number, 
/**
 * `face` (valeur faciale) | `zero`.
 */
ticket_valuation: string, final_table_seats: number, backup_retention: number, backup_day: number, backup_hour: number, };

export type BackupPayload = { file_name: string, created_at_ms: number, 
/**
 * `monthly` | `manual` | `premigration`.
 */
kind: string, size_bytes: number, };

export type BuyinRoiRowPayload = { buyin_min_cents: number, buyin_max_cents: number | null, kpis: PivotKpisPayload, };

export type ChipCurvePoint = { played_at: number, cumulative_net_bb: number, cumulative_ev_adjusted_net_bb: number, };

export type CommandError = { code: ErrorCode, params: { [key: string]: string }, };

export type DayOfWeekPivotRowPayload = { weekday: number, kpis: PivotKpisPayload, };

export type ErrorCode = "internal" | "database_error" | "data_dir_unavailable" | "import_already_running" | "invalid_setting" | "unsupported_language" | "backup_file_error" | "backup_corrupted" | "backup_not_found" | "import_error_not_found" | "import_error_not_reparsable" | "analytics_unavailable" | "file_unreadable";

export type FinishPercentileBucketPayload = { floor_percent: number, tournaments_count: number, };

export type HandClassCellPayload = { hand_class: string, hands_played: number, vpip: ReportCellPayload, pfr: ReportCellPayload, avg_net_bb: number | null, };

export type HandListRowPayload = { hand_id: number, played_at: number, tournament_name: string | null, level: number | null, position: string | null, eff_stack_bb: number | null, hole_cards: string | null, preflop_line: string | null, board: string | null, net_bb: number | null, allin_ev_diff_bb: number | null, tag_label_keys: Array<string>, };

export type HandReplayPayload = { hand_id: number, room_hand_id: string, tournament_name: string, table_max_seats: number, button_seat: number, level: number, sb: number, bb: number, ante: number, played_at: number, hero_pseudo: string | null, seats: Array<ReplaySeatSummaryPayload>, steps: Array<ReplayStepPayload>, final_pots: Array<ReplayPotPayload>, raw_text: string, all_in: ReplayAllInPayload | null, prev_hand_id: number | null, next_hand_id: number | null, };

export type HandsNewPayload = { hands_inserted: number, 
/**
 * Resultats de tournois rattaches pendant ce passage (M8-12).
 */
summaries_attached: number, };

export type HeroProfilePayload = { id: number, name: string, is_default: boolean, pseudos: Array<string>, };

export type HomeSnapshotPayload = { current_period: PeriodKpis, 
/**
 * `None` quand la periode courante est non bornee (filtre "tout",
 * M6-1) : pas de "periode precedente" bien definie a comparer.
 */
previous_period: PeriodKpis | null, profit_curve: Array<ProfitCurvePoint>, last_session: LastSessionPayload | null, import_status: ImportStatusPayload, };

export type HourPivotRowPayload = { hour: number, kpis: PivotKpisPayload, };

export type ImportErrorCountPayload = { code: string, status: string, count: number, };

export type ImportErrorGroupPayload = { file_id: number, file_path: string, code: string, count: number, last_created_at: number, };

export type ImportErrorPayload = { id: number, file_path: string, line_no: number | null, code: string, message: string, raw_excerpt: string | null, 
/**
 * `OPEN` | `RESOLVED` | `IGNORED`.
 */
status: string, created_at: number, };

export type ImportProgressPayload = { files_total: number, files_done: number, hands_inserted: number, hands_duplicate: number, hands_failed: number, 
/**
 * Mains hors perimetre (Omaha) ignorees sans erreur (M9-2).
 */
hands_skipped: number, };

export type ImportStatusPayload = { watched_roots_count: number, total_hands: number, unresolved_errors_count: number, };

export type ImportSummaryPayload = { files_scanned: number, files_imported: number, hands_inserted: number, hands_duplicate: number, hands_failed: number, 
/**
 * Mains hors perimetre (Omaha) ignorees sans erreur (M9-2).
 */
hands_skipped: number, summaries_attached: number, summaries_failed: number, cancelled: boolean, };

export type LastSessionPayload = { started_at: number, ended_at: number, hands: number, tournaments: number, profit_cents: number, best_tournament_name: string | null, best_tournament_profit_cents: number | null, worst_tournament_name: string | null, worst_tournament_profit_cents: number | null, };

export type MaintenanceInfoPayload = { data_dir: string, 
/**
 * Dossier des journaux (`<data_dir>/logs`, M2-5/M8-7).
 */
logs_dir: string, database_size_bytes: number, };

export type MonthPivotRowPayload = { month: number, kpis: PivotKpisPayload, };

export type PeriodKpis = { tournaments_count: number, cost_cents: number, fees_cents: number, profit_cents: number, roi: number | null, itm_rate: number | null, abi_cents: number | null, 
/**
 * Somme de `hand_players.allin_ev_diff_chips` en bb (M5-4).
 */
allin_ev_diff_bb: number, 
/**
 * `None` si aucune session n'a demarre dans la periode (pas de "$/h"
 * calculable, pas un vrai zero).
 */
dollars_per_hour_cents: number | null, };

export type PivotKpisPayload = { tournaments_count: number, cost_cents: number, fees_cents: number, profit_cents: number, roi: number | null, itm_rate: number | null, abi_cents: number | null, };

export type PivotRowPayload = { buyin_min_cents: number, buyin_max_cents: number | null, is_ko: boolean, tournaments_count: number, cost_cents: number, fees_cents: number, profit_cents: number, roi: number | null, itm_rate: number | null, abi_cents: number | null, };

export type ProfitCurvePoint = { tournament_id: number, started_at: number, cumulative_profit_cents: number, 
/**
 * Meme courbe hors bounties (PRD §13.5/G1 : "en superposition le
 * profit sans bounties").
 */
cumulative_profit_excluding_bounty_cents: number, };

export type ReparseOutcomePayload = { "kind": "Resolved" } | { "kind": "StillFailing", code: string, message: string, } | { "kind": "Ignored" };

export type ReparseReportPayload = { resolved: number, still_failing: number, ignored: number, };

export type ReplayAllInPayload = { street: string, is_estimated: boolean, players: Array<ReplayAllInPlayerPayload>, };

export type ReplayAllInPlayerPayload = { pseudo: string, equity: number, ev_chips: number, actual_won_chips: number, };

export type ReplayPotPayload = { label: string, amount: number, winners: Array<ReplayPotWinnerPayload>, };

export type ReplayPotWinnerPayload = { pseudo: string, amount: number, };

export type ReplaySeatStatePayload = { seat: number, pseudo: string, is_hero: boolean, stack: number, folded: boolean, all_in: boolean, cards: [string, string] | null, };

export type ReplaySeatSummaryPayload = { seat: number, pseudo: string, is_hero: boolean, starting_stack: number, bounty_cents: number | null, };

export type ReplayStepPayload = { street: string, pseudo: string, kind: string, amount: number | null, to_amount: number | null, is_all_in: boolean, shown_label: string | null, raw_line: number | null, board: Array<string>, pot_total: number, seats: Array<ReplaySeatStatePayload>, spr_before: number | null, bet_pct_pot: number | null, };

export type ReportCellPayload = { opportunities: number, actions: number, percentage: number | null, };

export type ReportRowPayload = { dimension_values: Array<string | null>, cells: Array<ReportCellPayload>, };

export type ResultsSnapshotPayload = { 
/**
 * G1, repris de M6-2. Filtrable par periode depuis M6-1.
 */
profit_curve: Array<ProfitCurvePoint>, 
/**
 * G2 : reel vs ajuste EV all-in, cumule, en bb.
 */
chip_curve: Array<ChipCurvePoint>, 
/**
 * G6, version "par jour" (semaine/mois/heatmap differes).
 */
volume: Array<VolumePointPayload>, 
/**
 * Pivot buy-in x KO/non-KO.
 */
pivot: Array<PivotRowPayload>, 
/**
 * Export CSV du pivot ci-dessus, deja pret (le frontend n'a qu'a le
 * proposer en telechargement, pas de logique de formatage cote UI).
 */
pivot_csv: string, 
/**
 * G3 : ROI par tranche de buy-in, tous formats confondus.
 */
roi_by_buyin: Array<BuyinRoiRowPayload>, roi_by_buyin_csv: string, 
/**
 * G5 : distribution des places de sortie en percentile des inscrits.
 * Pas de mise en evidence de "la bulle" (PRD §9.2) : bloquee,
 * `tournaments.paid_places` n'est jamais renseigne (absent du format de
 * summary Winamax, voir `gr_analytics::results`).
 */
finish_percentile_distribution: Array<FinishPercentileBucketPayload>, additional_kpis: AdditionalKpisPayload, 
/**
 * Pivot complet (§13.2) : dimensions supplementaires au pivot buy-in x
 * KO ci-dessus.
 */
pivot_speed: Array<SpeedPivotRowPayload>, pivot_speed_csv: string, pivot_day_of_week: Array<DayOfWeekPivotRowPayload>, pivot_day_of_week_csv: string, pivot_hour: Array<HourPivotRowPayload>, pivot_hour_csv: string, pivot_month: Array<MonthPivotRowPayload>, pivot_month_csv: string, };

export type SpeedPivotRowPayload = { speed: string | null, kpis: PivotKpisPayload, };

export type StatusSnapshotPayload = { hands_today: number, last_hand_at: number | null, watcher_run_state: WatcherRunState, };

export type TagPayload = { id: number, label_key: string, is_predefined: boolean, };

export type TournamentAllInRowPayload = { hand_id: number, played_at: number, level: number, allin_ev_diff_bb: number, net_bb: number | null, };

export type TournamentDetailPayload = { tournament_id: number, name: string, started_at: number | null, speed: string | null, is_ko: boolean, is_freeroll: boolean, status: string, buyin_prize_cents: number, buyin_bounty_cents: number, buyin_fee_cents: number, paid_with_ticket: boolean, entries_count: number, entrants: number | null, finish_position: number | null, prize_cents: number, bounty_cents: number, tickets_won_value_cents: number, profit_cents: number, played_seconds: number, 
/**
 * "Chronologie du tapis du Hero" (PRD §13.3) : tapis (jetons/bb) en
 * debut de chaque main, dans l'ordre chronologique.
 */
stack_curve: Array<TournamentStackPointPayload>, 
/**
 * Sous-ensemble de `stack_curve` dont `allin_ev_diff_bb` est connu.
 */
all_ins: Array<TournamentAllInRowPayload>, opponents: Array<TournamentOpponentRowPayload>, };

export type TournamentListRowPayload = { tournament_id: number, name: string, started_at: number | null, speed: string | null, is_ko: boolean, is_freeroll: boolean, status: string, buyin_prize_cents: number, buyin_bounty_cents: number, buyin_fee_cents: number, paid_with_ticket: boolean, entries_count: number, entrants: number | null, finish_position: number | null, prize_cents: number, bounty_cents: number, tickets_won_value_cents: number, profit_cents: number, hands_played: number, played_seconds: number, ev_diff_bb: number, };

export type TournamentOpponentRowPayload = { player_id: number, screen_name: string, hands_together: number, };

export type TournamentStackPointPayload = { hand_id: number, played_at: number, level: number, start_stack: number | null, stack_bb: number | null, net_chips: number | null, net_bb: number | null, };

export type VolumePointPayload = { day_epoch_ms: number, tournaments_count: number, };

export type WatcherRunState = "idle" | "active" | "paused";

export type WinamaxAccountPayload = { pseudo: string, history_dir: string, hand_file_count: number, };

