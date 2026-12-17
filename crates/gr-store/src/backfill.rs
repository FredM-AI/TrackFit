//! Retro-remplissage de colonnes `hand_players` prevues en base depuis
//! `0001_init.sql`/M2-1 mais calculees seulement a partir d'une story
//! ulterieure : `net_chips`/`net_bb` (M6-3), `hand_class` (M7-7), et
//! position/profondeur/flags preflop-postflop/EV all-in (M4-3/M4-4/M5-4,
//! trouve et corrige le 30/09 : confirme par Frederic via `just dev` que ses
//! mains reelles, importees le 28/09 via M2-3 **avant** que M4-3/M4-4
//! n'existent le 29/09, ont `position_group`/`vpip_opp`/etc. a `NULL` — la
//! colonne « Position » de l'ecran Mains affichait des tirets). Meme gap que
//! `net_chips`/`hand_class` avant leurs propres correctifs : une colonne
//! prevue en base des `0001_init.sql` n'est pas calculee des sa creation,
//! seulement a partir de la story qui l'exploite le plus. Relit `hand_raw`
//! (seule source du detail des mains deja importees ; `PotResult`/
//! `hero_cards` ne vivent qu'en memoire pendant le parsing, jamais persistes
//! autrement) et reparse (Winamax uniquement, seule salle supportee en V1,
//! meme convention que `gr_ingest::reparse_import_error`).
//!
//! **`position_group IS NULL` n'est pas toujours un marqueur "jamais
//! traite"** : un siege "assis mais non distribue" (`docs/formats/winamax.md`
//! §4, exclu de la main par construction, 7 cas par fichier dans le corpus
//! reel) a `position_group` a `NULL` a vie, meme fraichement importe —
//! meme acceptation que les autres backfills de ce module (un faux positif
//! occasionnel, jamais une perte de donnees, cf. `backfill_hand_class`).
//!
//! **Note pour une future story de nettoyage** : ces trois retro-
//! remplissages (`backfill_net_chips`, `backfill_hand_class`,
//! `backfill_seat_stats`) reparsent chacun independamment `hand_raw` pour
//! les memes mains anciennes si plusieurs colonnes manquent a la fois —
//! redondant mais sans risque (chaque passe est idempotente et peu
//! frequente, seulement au demarrage). Les consolider en un seul passage
//! serait un refactoring opportuniste hors de ce correctif, pas fait ici
//! (CLAUDE.md §9).
//!
//! **M8-0 (16/12) — execution par lots, sans bloquer les autres ecritures.**
//! La premiere version faisait chaque rattrapage dans une seule transaction
//! en tenant le mutex du writer du debut a la fin : sur les 61 966 mains
//! reelles de Frederic, la fenetre restait figee de longues minutes
//! (`set_filter_state` attendait ce mutex sur le thread principal), et
//! fermer l'app faisait tout perdre. Desormais, pour chaque lot de
//! [`BACKFILL_BATCH_SIZE`] mains :
//! 1. lecture de `hand_raw` + reparse + calcul **sans** le mutex du writer
//!    (connexion du pool de lecture, WAL) — c'est la partie couteuse ;
//! 2. ecriture du lot dans une transaction courte, seule section qui tient
//!    le mutex du writer.
//!
//! Un curseur `hand_id` croissant garantit qu'une main non retraitable
//! (texte brut illisible ou qui ne reparse plus, siege introuvable, siege
//! non distribue dont `position_group` reste `NULL` a vie) n'est vue qu'une
//! fois par passe. Une passe terminee est memorisee dans `settings`
//! (`backfill_done_<nom>`) : les lancements suivants ne la refont pas (les
//! mains importees ensuite sont calculees par l'import normal).

use gr_core::HandRecord;
use rusqlite::{params, Connection, OptionalExtension, Transaction};

use crate::error::StoreError;
use crate::repo::compute_seat_stats;
use crate::store::Store;

/// Tres au-dessus de la taille reelle d'une main (quelques Ko, meme la plus
/// longue multiway du corpus) : marge large plutot qu'une estimation fine,
/// `zstd::bulk::decompress` a juste besoin d'un plafond.
const MAX_HAND_TEXT_BYTES: usize = 1_000_000;

/// Nombre de mains par lot (M8-0) : le mutex du writer n'est tenu que le
/// temps d'ecrire un lot (quelques millisecondes), et une interruption ne
/// perd au plus qu'un lot.
pub const BACKFILL_BATCH_SIZE: i64 = 500;

/// Bilan d'une passe de rattrapage (M8-0).
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct BackfillReport {
    /// Mains recalculees et ecrites.
    pub processed: usize,
    /// Mains candidates non retraitables (texte brut absent, illisible ou
    /// qui ne reparse plus) : laissees telles quelles, sans etre retentees
    /// aux lancements suivants.
    pub skipped: usize,
}

/// Relit et reparse le texte brut d'une main (`None` si absent, illisible
/// ou s'il ne reparse plus).
fn load_hand(conn: &Connection, hand_id: i64) -> Result<Option<HandRecord>, StoreError> {
    let raw: Option<Vec<u8>> = conn
        .query_row(
            "SELECT data FROM hand_raw WHERE hand_id = ?1",
            [hand_id],
            |row| row.get(0),
        )
        .optional()?;
    let Some(compressed) = raw else {
        return Ok(None);
    };
    let Ok(decompressed) = zstd::bulk::decompress(&compressed, MAX_HAND_TEXT_BYTES) else {
        return Ok(None);
    };
    let Ok(text) = String::from_utf8(decompressed) else {
        return Ok(None);
    };
    Ok(gr_parser_winamax::WinamaxParser::parse_hand(&text).ok())
}

/// `(player_id, pseudo)` de chaque ligne `hand_players` de la main.
fn load_seats(conn: &Connection, hand_id: i64) -> Result<Vec<(i64, String)>, StoreError> {
    let mut stmt = conn.prepare_cached(
        "SELECT hp.player_id, p.screen_name FROM hand_players hp
         JOIN players p ON p.id = hp.player_id
         WHERE hp.hand_id = ?1",
    )?;
    let seats = stmt
        .query_map([hand_id], |row| Ok((row.get(0)?, row.get(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(seats)
}

/// Moteur commun aux trois rattrapages (M8-0) : parcourt les `hand_id`
/// candidats (`candidates_sql`, parametres `?1` = curseur exclusif, `?2` =
/// taille de lot, trie par `hand_id`) par lots, calcule chaque main avec
/// `prepare` hors du mutex du writer, puis ecrit le lot avec `apply` dans
/// une transaction courte. Marque la passe terminee dans `settings` sous
/// `done_key`.
fn run_batched<U>(
    store: &Store,
    done_key: &str,
    candidates_sql: &str,
    prepare: impl Fn(&Connection, i64, &HandRecord) -> Result<U, StoreError>,
    apply: impl Fn(&Transaction<'_>, i64, &U) -> Result<(), StoreError>,
) -> Result<BackfillReport, StoreError> {
    if store.get_setting(done_key)?.as_deref() == Some("true") {
        return Ok(BackfillReport::default());
    }

    let mut report = BackfillReport::default();
    let mut cursor = 0i64;
    loop {
        let mut prepared: Vec<(i64, U)> = Vec::new();
        {
            let reader = store.reader()?;
            let hand_ids: Vec<i64> = {
                let mut stmt = reader.prepare_cached(candidates_sql)?;
                let rows =
                    stmt.query_map(params![cursor, BACKFILL_BATCH_SIZE], |row| row.get(0))?;
                rows.collect::<rusqlite::Result<Vec<_>>>()?
            };
            let Some(&last) = hand_ids.last() else {
                break;
            };
            cursor = last;
            for hand_id in hand_ids {
                match load_hand(&reader, hand_id)? {
                    Some(hand) => prepared.push((hand_id, prepare(&reader, hand_id, &hand)?)),
                    None => report.skipped += 1,
                }
            }
        }

        {
            let mut writer = store.writer();
            let tx = writer.transaction()?;
            for (hand_id, update) in &prepared {
                apply(&tx, *hand_id, update)?;
            }
            tx.commit()?;
        }
        report.processed += prepared.len();
        // Laisse une chance aux autres ecrivains en attente du mutex avant
        // le lot suivant (le mutex standard n'est pas equitable).
        std::thread::yield_now();
    }

    store.set_setting(done_key, "true")?;
    Ok(report)
}

/// Calcule `net_chips`/`net_bb` pour toutes les mains dont `hand_players` ne
/// les a pas encore (`net_chips IS NULL`, marqueur des mains importees avant
/// M6-3). Une main dont le texte brut ne reparse plus (jamais observe, mais
/// pas exclu par construction) est comptee dans `skipped` sans faire echouer
/// le reste.
///
/// # Errors
/// Renvoie une [`StoreError`] si une lecture ou une ecriture SQLite echoue.
pub(crate) fn backfill_net_chips(store: &Store) -> Result<BackfillReport, StoreError> {
    run_batched(
        store,
        "backfill_done_net_chips",
        "SELECT DISTINCT hand_id FROM hand_players
         WHERE net_chips IS NULL AND hand_id > ?1 ORDER BY hand_id LIMIT ?2",
        |reader, hand_id, hand| {
            Ok(load_seats(reader, hand_id)?
                .into_iter()
                .map(|(player_id, pseudo)| {
                    (
                        player_id,
                        gr_stats::compute_net_chips(hand, &pseudo),
                        gr_stats::compute_net_bb(hand, &pseudo),
                    )
                })
                .collect::<Vec<_>>())
        },
        |tx, hand_id, seats| {
            for (player_id, net_chips, net_bb) in seats {
                tx.execute(
                    "UPDATE hand_players SET net_chips = ?1, net_bb = ?2
                     WHERE hand_id = ?3 AND player_id = ?4",
                    params![net_chips, net_bb, hand_id, player_id],
                )?;
            }
            Ok(())
        },
    )
}

/// Mise a jour de la `hand_class` Hero d'une main. Le `+` devant `is_hero`
/// est volontaire (M8-0, 16/12) : sans lui, SQLite choisit l'index
/// `ix_hp_hero (is_hero, player_id)` et parcourt **toutes** les lignes Hero
/// a chaque main (cout quadratique : 12 mains/s sur les 61 966 mains reelles
/// de Frederic) au lieu de chercher par `hand_id` dans la cle primaire.
const UPDATE_HERO_HAND_CLASS_SQL: &str =
    "UPDATE hand_players SET hand_class = ?1 WHERE hand_id = ?2 AND +is_hero = 1";

/// Calcule `hand_players.hand_class` (PRD §13.5, ex. `'AKs'`, `'TT'`,
/// `'Q9o'`) pour les mains dont la ligne Hero ne l'a pas encore
/// (`hand_class IS NULL AND is_hero = 1`, marqueur des mains importees
/// avant M7-7). **Hero uniquement** (meme garde que `hole_cards` dans
/// `repo::insert_hand_players`) : les cartes des adversaires ne sont
/// jamais connues avant un `Shows` en cours de main et ne sont pas
/// persistees pour eux.
///
/// # Errors
/// Renvoie une [`StoreError`] si une lecture ou une ecriture SQLite echoue.
pub(crate) fn backfill_hand_class(store: &Store) -> Result<BackfillReport, StoreError> {
    run_batched(
        store,
        "backfill_done_hand_class",
        "SELECT DISTINCT hand_id FROM hand_players
         WHERE hand_class IS NULL AND is_hero = 1 AND hand_id > ?1 ORDER BY hand_id LIMIT ?2",
        |_reader, _hand_id, hand| {
            Ok(hand
                .hero_cards
                .map(|(a, b)| gr_stats::compute_hand_class(a, b)))
        },
        |tx, hand_id, hand_class| {
            tx.execute(UPDATE_HERO_HAND_CLASS_SQL, params![hand_class, hand_id])?;
            Ok(())
        },
    )
}

/// Calcule position/profondeur/flags preflop-postflop/EV all-in
/// (`hand_players.position_group IS NULL`, marqueur des mains importees
/// avant que M4-3/M4-4/M5-4 ne calculent ces colonnes — trouve le 30/09,
/// voir la doc de module) pour **tous les sieges** de la main (pas
/// seulement Hero : ces colonnes servent aussi aux adversaires pour les
/// contextes de stats). Reutilise `repo::compute_seat_stats`, exactement
/// la meme fonction que l'import normal (`repo::insert_hand_players`) —
/// aucune divergence possible entre les deux chemins.
///
/// # Errors
/// Renvoie une [`StoreError`] si une lecture ou une ecriture SQLite echoue.
pub(crate) fn backfill_seat_stats(store: &Store) -> Result<BackfillReport, StoreError> {
    run_seat_stats_pass(
        store,
        "backfill_done_seat_stats",
        "SELECT DISTINCT hand_id FROM hand_players
         WHERE position_group IS NULL AND hand_id > ?1 ORDER BY hand_id LIMIT ?2",
    )
}

/// Recalcule les stats de siege de **toutes** les mains, une seule fois
/// (M4-8, 16/12) : la validation croisee a montre que `gr-stats` comptait
/// la ligne `collected` comme une decision preflop (fausses opportunites
/// VPIP/PFR/RFI sur les walks, 3-bet et defense de steal apres un open
/// non suivi). Les mains importees avant le correctif gardaient ces flags
/// faux ; cette passe les remet en accord avec le calcul actuel.
///
/// # Errors
/// Renvoie une [`StoreError`] si une lecture ou une ecriture SQLite echoue.
pub(crate) fn recompute_seat_stats_after_m4_8(store: &Store) -> Result<BackfillReport, StoreError> {
    run_seat_stats_pass(
        store,
        "backfill_done_seat_stats_recompute_m4_8",
        "SELECT DISTINCT hand_id FROM hand_players
         WHERE hand_id > ?1 ORDER BY hand_id LIMIT ?2",
    )
}

/// Recalcule les stats de siege de **toutes** les mains, une seule fois
/// (M9-3, 17/12) : les positions sont desormais ancrees sur les blindes
/// postees (bouton mort, siege du bouton non servi, petite blinde morte) et
/// le siege avant le bouton est CO a 4 joueurs. Les positions et les flags
/// qui en dependent (ATS, FSTEAL/RSTEAL, profondeur effective...) sont remis
/// en accord avec ce calcul.
///
/// # Errors
/// Renvoie une [`StoreError`] si une lecture ou une ecriture SQLite echoue.
pub(crate) fn recompute_seat_stats_after_m9_3(store: &Store) -> Result<BackfillReport, StoreError> {
    run_seat_stats_pass(
        store,
        "backfill_done_seat_stats_recompute_m9_3",
        "SELECT DISTINCT hand_id FROM hand_players
         WHERE hand_id > ?1 ORDER BY hand_id LIMIT ?2",
    )
}

/// Passe commune aux fonctions ci-dessus : recalcule et ecrit les
/// stats de siege des mains candidates.
fn run_seat_stats_pass(
    store: &Store,
    done_key: &str,
    candidates_sql: &str,
) -> Result<BackfillReport, StoreError> {
    run_batched(
        store,
        done_key,
        candidates_sql,
        |reader, hand_id, hand| {
            let positions = gr_stats::assign_positions(hand);
            let allin_event = gr_equity::detect_all_in_event(hand);
            Ok(load_seats(reader, hand_id)?
                .into_iter()
                .filter_map(|(player_id, pseudo)| {
                    let seat_info = hand.seats.iter().find(|s| s.pseudo == pseudo)?;
                    Some((
                        player_id,
                        compute_seat_stats(hand, seat_info, &positions, allin_event.as_ref()),
                    ))
                })
                .collect::<Vec<_>>())
        },
        |tx, hand_id, seats| {
            for (player_id, stats) in seats {
                apply_seat_stats_update(tx, hand_id, *player_id, stats)?;
            }
            Ok(())
        },
    )
}

/// Applique un [`SeatStats`](crate::repo::SeatStats) recalcule a la ligne
/// `hand_players` existante — separee de [`backfill_seat_stats`] pour
/// rester sous la limite de lignes de `clippy::pedantic`.
fn apply_seat_stats_update(
    tx: &rusqlite::Transaction<'_>,
    hand_id: i64,
    player_id: i64,
    s: &crate::repo::SeatStats,
) -> Result<(), StoreError> {
    tx.execute(
        "UPDATE hand_players SET
            position = ?1, position_group = ?2, stack_bb = ?3, eff_stack_bb = ?4,
            depth_bucket = ?5, eff_depth_bucket = ?6, preflop_line = ?7,
            vpip_opp = ?8, vpip = ?9, pfr = ?10,
            rfi_opp = ?11, rfi = ?12, limp = ?13, oshove = ?14,
            tb_opp = ?15, tb = ?16, f3b_opp = ?17, f3b = ?18, fb_opp = ?19, fb = ?20,
            ats_opp = ?21, ats = ?22, fsteal_opp = ?23, fsteal = ?24, rsteal = ?25,
            saw_flop = ?26, saw_turn = ?27, saw_river = ?28,
            went_sd = ?29, won_sd = ?30, won_hand = ?31,
            cbf_opp = ?32, cbf = ?33, cbt_opp = ?34, cbt = ?35, fcbf_opp = ?36, fcbf = ?37,
            pf_bets = ?38, pf_raises = ?39, pf_calls = ?40, pf_folds = ?41, pf_checks = ?42,
            allin_ev_diff_chips = ?43
         WHERE hand_id = ?44 AND player_id = ?45",
        params![
            s.position_label,
            s.position_group_label,
            s.stack_bb,
            s.eff_stack_bb,
            s.depth_bucket,
            s.eff_depth_bucket,
            s.preflop_line,
            s.vpip.opp,
            s.vpip.act,
            s.pfr.act,
            s.rfi.opp,
            s.rfi.act,
            s.limp.act,
            s.oshove.act,
            s.three_bet.opp,
            s.three_bet.act,
            s.f3b.opp,
            s.f3b.act,
            s.four_bet.opp,
            s.four_bet.act,
            s.ats.opp,
            s.ats.act,
            s.fsteal.opp,
            s.fsteal.act,
            s.rsteal.act,
            s.saw_flop,
            s.saw_turn,
            s.saw_river,
            s.went_sd,
            s.won_sd,
            s.won_hand,
            s.cbf.opp,
            s.cbf.act,
            s.cbt.opp,
            s.cbt.act,
            s.fcbf.opp,
            s.fcbf.act,
            s.postflop_counts.bets,
            s.postflop_counts.raises,
            s.postflop_counts.calls,
            s.postflop_counts.folds,
            s.postflop_counts.checks,
            s.allin_ev_diff_chips,
            hand_id,
            player_id,
        ],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use gr_parser_api::Room;
    use gr_parser_winamax::{split_hand_blocks, WinamaxParser};

    use super::*;
    use crate::repo::HandInsert;

    fn open_store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("store should open");
        (dir, store)
    }

    fn obelisk_hands() -> Vec<(String, gr_core::HandRecord)> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../fixtures/winamax/mtt/space-ko-3max-itm-reentry/20260923_OBELISK - TRIDENT SPACE KO(1173012730)_real_holdem_no-limit.txt",
        );
        let text = std::fs::read_to_string(path).expect("real OBELISK hands should be readable");
        let (blocks, _offset) = split_hand_blocks(&text);
        blocks
            .into_iter()
            .map(|block| {
                let hand = WinamaxParser::parse_hand(block).expect("fixture hand should parse");
                (block.to_string(), hand)
            })
            .collect()
    }

    /// Simule une main importee avant M6-3 : `net_chips`/`net_bb` mis a NULL
    /// juste apres l'import normal (qui les remplit deja depuis cette
    /// story), pour tester le retro-remplissage independamment de
    /// l'insertion elle-meme.
    fn clear_net_chips(conn: &Connection) {
        conn.execute(
            "UPDATE hand_players SET net_chips = NULL, net_bb = NULL",
            [],
        )
        .expect("clearing net_chips should succeed");
    }

    #[test]
    fn backfill_is_a_no_op_when_nothing_needs_it() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");

        let processed = backfill_net_chips(&store)
            .expect("backfill should succeed")
            .processed;
        assert_eq!(processed, 0, "l'import normal calcule deja net_chips");
    }

    #[test]
    fn backfill_recomputes_net_chips_matching_what_a_fresh_import_would_produce() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");

        let before: Vec<(i64, i64, Option<i64>)> = {
            let conn = store.writer();
            let mut stmt = conn
                .prepare("SELECT hand_id, player_id, net_chips FROM hand_players ORDER BY hand_id, player_id")
                .unwrap();
            stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };

        clear_net_chips(&store.writer());
        let processed = backfill_net_chips(&store)
            .expect("backfill should succeed")
            .processed;
        assert_eq!(processed, hands.len());

        let after: Vec<(i64, i64, Option<i64>)> = {
            let conn = store.writer();
            let mut stmt = conn
                .prepare("SELECT hand_id, player_id, net_chips FROM hand_players ORDER BY hand_id, player_id")
                .unwrap();
            stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };

        assert_eq!(
            before, after,
            "le retro-remplissage doit reproduire exactement le calcul de l'import normal"
        );
    }

    /// Simule une main importee avant M7-7 : `hand_class` de la ligne Hero
    /// mis a NULL juste apres l'import normal (qui le remplit deja depuis
    /// cette story), pour tester le retro-remplissage independamment de
    /// l'insertion elle-meme.
    fn clear_hand_class(conn: &Connection) {
        conn.execute(
            "UPDATE hand_players SET hand_class = NULL WHERE is_hero = 1",
            [],
        )
        .expect("clearing hand_class should succeed");
    }

    #[test]
    fn hand_class_backfill_is_a_no_op_when_nothing_needs_it() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");

        let processed = backfill_hand_class(&store)
            .expect("backfill should succeed")
            .processed;
        assert_eq!(processed, 0, "l'import normal calcule deja hand_class");
    }

    #[test]
    fn hand_class_backfill_recomputes_matching_what_a_fresh_import_would_produce() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");

        let before: Vec<(i64, Option<String>)> = {
            let conn = store.writer();
            let mut stmt = conn
                .prepare("SELECT hand_id, hand_class FROM hand_players WHERE is_hero = 1 ORDER BY hand_id")
                .unwrap();
            stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };
        assert!(
            before.iter().any(|(_, class)| class.is_some()),
            "au moins une main du corpus devrait avoir une hand_class Hero calculee"
        );

        clear_hand_class(&store.writer());
        let processed = backfill_hand_class(&store)
            .expect("backfill should succeed")
            .processed;
        assert_eq!(processed, hands.len());

        let after: Vec<(i64, Option<String>)> = {
            let conn = store.writer();
            let mut stmt = conn
                .prepare("SELECT hand_id, hand_class FROM hand_players WHERE is_hero = 1 ORDER BY hand_id")
                .unwrap();
            stmt.query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
                .unwrap()
                .collect::<rusqlite::Result<Vec<_>>>()
                .unwrap()
        };

        assert_eq!(
            before, after,
            "le retro-remplissage doit reproduire exactement le calcul de l'import normal"
        );
    }

    /// Simule une main importee avant M4-3/M4-4/M5-4 (30/09, le gap trouve
    /// via `just dev` sur les vraies mains de Frederic importees le 28/09) :
    /// remet a NULL les colonnes de `SeatStats` juste apres l'import normal
    /// (qui les remplit deja depuis ces stories), pour tester le
    /// retro-remplissage independamment de l'insertion elle-meme.
    fn clear_seat_stats(conn: &Connection) {
        conn.execute(
            "UPDATE hand_players SET
                position = NULL, position_group = NULL, stack_bb = NULL, eff_stack_bb = NULL,
                depth_bucket = NULL, eff_depth_bucket = NULL, preflop_line = NULL,
                vpip_opp = NULL, vpip = NULL, pfr = NULL,
                rfi_opp = NULL, rfi = NULL, limp = NULL, oshove = NULL,
                tb_opp = NULL, tb = NULL, f3b_opp = NULL, f3b = NULL, fb_opp = NULL, fb = NULL,
                ats_opp = NULL, ats = NULL, fsteal_opp = NULL, fsteal = NULL, rsteal = NULL,
                saw_flop = NULL, saw_turn = NULL, saw_river = NULL,
                went_sd = NULL, won_sd = NULL, won_hand = NULL,
                cbf_opp = NULL, cbf = NULL, cbt_opp = NULL, cbt = NULL, fcbf_opp = NULL, fcbf = NULL,
                pf_bets = NULL, pf_raises = NULL, pf_calls = NULL, pf_folds = NULL, pf_checks = NULL,
                allin_ev_diff_chips = NULL",
            [],
        )
        .expect("clearing seat stats should succeed");
    }

    type SeatStatsSnapshot = (
        i64,
        i64,
        Option<String>,
        Option<String>,
        Option<i64>,
        Option<i64>,
        Option<String>,
        Option<f64>,
    );

    fn seat_stats_snapshot(conn: &Connection) -> Vec<SeatStatsSnapshot> {
        let mut stmt = conn
            .prepare(
                "SELECT hand_id, player_id, position, position_group, vpip_opp, vpip,
                        preflop_line, allin_ev_diff_chips
                 FROM hand_players ORDER BY hand_id, player_id",
            )
            .unwrap();
        stmt.query_map([], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
            ))
        })
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap()
    }

    /// Main synthetique avec uniquement des sieges distribues (`dealt_in:
    /// true` partout) : contrairement a `obelisk_hands()`, dont le corpus
    /// reel contient 7 sieges "assis mais non distribues" par fichier
    /// (`docs/formats/winamax.md` §4, exclus de la main par construction —
    /// `position_group` y reste `NULL` a vie, meme fraichement importe),
    /// cette main garantit que rien ne devrait avoir besoin d'un
    /// retro-remplissage juste apres son import.
    fn fully_dealt_hand() -> gr_core::HandRecord {
        use gr_core::{ActionKind, ActionRecord, Chips, SeatInfo, Street};
        gr_core::HandRecord {
            room_hand_id: "#seat-stats-1".to_string(),
            tournament_name: "T".to_string(),
            tournament_room_id: "1".to_string(),
            table_name: "T(1)#1".to_string(),
            table_max_seats: 3,
            button_seat: 1,
            level: 1,
            sb: Chips::from_i64(10),
            bb: Chips::from_i64(20),
            ante: Chips::ZERO,
            played_at: 0,
            seats: vec![
                SeatInfo {
                    seat: 1,
                    pseudo: "Hero".to_string(),
                    starting_stack: Chips::from_i64(1000),
                    bounty: None,
                    dealt_in: true,
                },
                SeatInfo {
                    seat: 2,
                    pseudo: "V1".to_string(),
                    starting_stack: Chips::from_i64(1000),
                    bounty: None,
                    dealt_in: true,
                },
                SeatInfo {
                    seat: 3,
                    pseudo: "V2".to_string(),
                    starting_stack: Chips::from_i64(1000),
                    bounty: None,
                    dealt_in: true,
                },
            ],
            actions: vec![
                ActionRecord {
                    street: Street::Preflop,
                    pseudo: "V1".to_string(),
                    kind: ActionKind::PostSmallBlind,
                    amount: Some(Chips::from_i64(10)),
                    to_amount: None,
                    is_all_in: false,
                    pot: None,
                    shown_cards: None,
                    shown_label: None,
                },
                ActionRecord {
                    street: Street::Preflop,
                    pseudo: "V2".to_string(),
                    kind: ActionKind::PostBigBlind,
                    amount: Some(Chips::from_i64(20)),
                    to_amount: None,
                    is_all_in: false,
                    pot: None,
                    shown_cards: None,
                    shown_label: None,
                },
                ActionRecord {
                    street: Street::Preflop,
                    pseudo: "Hero".to_string(),
                    kind: ActionKind::Fold,
                    amount: None,
                    to_amount: None,
                    is_all_in: false,
                    pot: None,
                    shown_cards: None,
                    shown_label: None,
                },
                ActionRecord {
                    street: Street::Preflop,
                    pseudo: "V1".to_string(),
                    kind: ActionKind::Fold,
                    amount: None,
                    to_amount: None,
                    is_all_in: false,
                    pot: None,
                    shown_cards: None,
                    shown_label: None,
                },
            ],
            board: vec![],
            pots: vec![],
            total_pot: Chips::ZERO,
            rake: Chips::ZERO,
            uncalled_excess: Chips::ZERO,
            hero_pseudo: Some("Hero".to_string()),
            hero_cards: None,
            parser_version: "0.0.1".to_string(),
        }
    }

    #[test]
    fn seat_stats_backfill_is_a_no_op_when_nothing_needs_it() {
        let (_dir, store) = open_store();
        let hand = fully_dealt_hand();
        store
            .insert_hands(
                Room::Winamax,
                &[HandInsert {
                    hand: &hand,
                    raw_text: "irrelevant",
                }],
            )
            .expect("insertion should succeed");

        let processed = backfill_seat_stats(&store)
            .expect("backfill should succeed")
            .processed;
        assert_eq!(
            processed, 0,
            "l'import normal calcule deja les stats de siege"
        );
    }

    #[test]
    fn seat_stats_backfill_recomputes_matching_what_a_fresh_import_would_produce_for_every_seat() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");

        let before = seat_stats_snapshot(&store.writer());
        assert!(
            before.iter().any(|(_, _, position, ..)| position.is_some()),
            "au moins un siege du corpus devrait avoir une position calculee"
        );

        clear_seat_stats(&store.writer());
        let processed = backfill_seat_stats(&store)
            .expect("backfill should succeed")
            .processed;
        assert_eq!(processed, hands.len());

        let after = seat_stats_snapshot(&store.writer());
        assert_eq!(
            before, after,
            "le retro-remplissage doit reproduire exactement le calcul de l'import normal, pour tous les sieges (pas seulement Hero)"
        );
    }

    /// M8-0 (16/12) : les sieges « assis mais non distribues » du corpus reel
    /// gardent `position_group` a `NULL` a vie ; avant M8-0, leurs mains
    /// etaient donc reparsees a chaque lancement. Une passe terminee ne doit
    /// plus etre refaite.
    #[test]
    fn a_completed_backfill_pass_is_not_repeated_at_the_next_launch() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");

        let first = backfill_seat_stats(&store).expect("first pass should succeed");
        assert!(
            first.processed > 0,
            "les mains avec un siege non distribue sont candidates a la premiere passe"
        );

        let second = backfill_seat_stats(&store).expect("second pass should succeed");
        assert_eq!(second, BackfillReport::default());
    }

    /// Une main dont le texte brut ne reparse plus est comptee comme
    /// ignoree, sans faire echouer la passe ni bloquer les autres mains.
    #[test]
    fn an_unparseable_hand_is_skipped_without_failing_the_pass() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");
        clear_net_chips(&store.writer());
        let garbage = zstd::bulk::compress(b"not a hand", 3).expect("compress");
        store
            .writer()
            .execute(
                "UPDATE hand_raw SET data = ?1 WHERE hand_id = (SELECT MIN(hand_id) FROM hand_raw)",
                [garbage],
            )
            .expect("corrupting one raw hand should succeed");

        let report = backfill_net_chips(&store).expect("backfill should succeed");
        assert_eq!(report.skipped, 1);
        assert_eq!(report.processed, hands.len() - 1);
    }

    /// M4-8 (16/12) : la passe de recalcul reecrit des flags faux (simules
    /// ici en inversant `vpip_opp`) puis ne se refait plus.
    #[test]
    fn the_m4_8_recompute_fixes_stale_flags_once() {
        let (_dir, store) = open_store();
        let hands = obelisk_hands();
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");
        let before = seat_stats_snapshot(&store.writer());
        store
            .writer()
            .execute(
                "UPDATE hand_players SET vpip_opp = 1 - vpip_opp WHERE vpip_opp IS NOT NULL",
                [],
            )
            .expect("corrupt flags");

        let first = recompute_seat_stats_after_m4_8(&store).expect("recompute should succeed");
        assert_eq!(first.processed, hands.len());
        assert_eq!(seat_stats_snapshot(&store.writer()), before);

        let second = recompute_seat_stats_after_m4_8(&store).expect("second pass");
        assert_eq!(second, BackfillReport::default());
    }

    /// M9-3 (17/12) : une main a bouton mort importee avant le correctif
    /// (positions `NULL`) recoit ses positions, une seule fois.
    #[test]
    fn the_m9_3_recompute_assigns_positions_to_a_dead_button_hand_once() {
        let (_dir, store) = open_store();
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../fixtures/winamax/edge-cases/dead-button-empty-seat/20260121_Kill The Fish(1035773834)_real_holdem_no-limit.txt",
        );
        let text = std::fs::read_to_string(path).expect("read fixture");
        let raw_text = text.trim_end_matches('\n');
        let hand = WinamaxParser::parse_hand(raw_text).expect("parse fixture");
        store
            .insert_hands(
                Room::Winamax,
                &[HandInsert {
                    hand: &hand,
                    raw_text,
                }],
            )
            .expect("insertion should succeed");
        let hero_position = |store: &Store| -> Option<String> {
            store
                .writer()
                .query_row(
                    "SELECT position FROM hand_players WHERE is_hero = 1",
                    [],
                    |row| row.get(0),
                )
                .expect("hero row")
        };
        assert_eq!(hero_position(&store).as_deref(), Some("CO"));
        store
            .writer()
            .execute(
                "UPDATE hand_players SET position = NULL, ats_opp = NULL",
                [],
            )
            .expect("simulate a hand imported before M9-3");

        let first = recompute_seat_stats_after_m9_3(&store).expect("recompute should succeed");
        assert_eq!(first.processed, 1);
        assert_eq!(hero_position(&store).as_deref(), Some("CO"));

        let second = recompute_seat_stats_after_m9_3(&store).expect("second pass");
        assert_eq!(second, BackfillReport::default());
    }

    /// M8-0 (16/12) : la mise a jour de `hand_class` doit chercher par
    /// `hand_id` (cle primaire), pas parcourir l'index `ix_hp_hero`.
    #[test]
    fn hand_class_update_searches_by_hand_id_not_by_the_hero_index() {
        let (_dir, store) = open_store();
        let writer = store.writer();
        let plan: Vec<String> = writer
            .prepare(&format!("EXPLAIN QUERY PLAN {UPDATE_HERO_HAND_CLASS_SQL}"))
            .unwrap()
            .query_map(params![None::<String>, 1], |row| row.get::<_, String>(3))
            .unwrap()
            .collect::<rusqlite::Result<Vec<_>>>()
            .unwrap();
        assert!(
            plan.iter().any(|step| step.contains("hand_id=?")),
            "plan inattendu : {plan:?}"
        );
        assert!(
            !plan.iter().any(|step| step.contains("ix_hp_hero")),
            "plan inattendu : {plan:?}"
        );
    }

    /// Toutes les mains du corpus commite (`fixtures/winamax/**`, summaries
    /// exclus) : ~1700 mains, assez pour qu'un rattrapage dure plusieurs
    /// secondes en build de test.
    fn whole_corpus_hands() -> Vec<(String, gr_core::HandRecord)> {
        fn walk(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
            for entry in std::fs::read_dir(dir).expect("fixtures dir should be readable") {
                let path = entry.expect("dir entry").path();
                if path.is_dir() {
                    walk(&path, out);
                } else if path.extension().is_some_and(|e| e == "txt")
                    && !path
                        .file_name()
                        .is_some_and(|n| n.to_string_lossy().to_lowercase().contains("summary"))
                {
                    out.push(path);
                }
            }
        }
        let mut files = Vec::new();
        walk(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/winamax"),
            &mut files,
        );
        files.sort();
        let mut hands = Vec::new();
        for file in files {
            let text = std::fs::read_to_string(&file).expect("fixture should be readable");
            let (blocks, _offset) = split_hand_blocks(&text);
            for block in blocks {
                if let Ok(hand) = WinamaxParser::parse_hand(block) {
                    hands.push((block.to_string(), hand));
                }
            }
        }
        hands
    }

    /// M8-0 (16/12) : un rattrapage en cours ne doit jamais bloquer une
    /// ecriture concurrente (ex. `set_filter_state` depuis l'UI) plus d'une
    /// seconde. Avant M8-0, le rattrapage tenait le mutex du writer pendant
    /// toute sa duree (une seule transaction), ce qui figeait la fenetre.
    #[test]
    fn a_running_backfill_never_blocks_a_concurrent_write_for_more_than_one_second() {
        use std::sync::atomic::{AtomicBool, Ordering};
        use std::sync::Arc;
        use std::time::{Duration, Instant};

        let dir = tempfile::tempdir().expect("temp dir");
        let store = Arc::new(crate::Store::open(dir.path()).expect("store should open"));
        let hands = whole_corpus_hands();
        assert!(
            hands.len() > 1000,
            "le corpus devrait compter plus de 1000 mains"
        );
        let inserts: Vec<HandInsert<'_>> = hands
            .iter()
            .map(|(raw_text, hand)| HandInsert { hand, raw_text })
            .collect();
        store
            .insert_hands(Room::Winamax, &inserts)
            .expect("insertion should succeed");
        clear_seat_stats(&store.writer());

        let finished = Arc::new(AtomicBool::new(false));
        let worker = {
            let store = Arc::clone(&store);
            let finished = Arc::clone(&finished);
            std::thread::spawn(move || {
                let result = store.backfill_seat_stats();
                finished.store(true, Ordering::SeqCst);
                result
            })
        };

        let mut writes_during_backfill = 0u32;
        let mut slowest = Duration::ZERO;
        while !finished.load(Ordering::SeqCst) {
            let started = Instant::now();
            store
                .set_setting("test_concurrent_write", "\"x\"")
                .expect("concurrent write should succeed");
            slowest = slowest.max(started.elapsed());
            writes_during_backfill += 1;
            std::thread::sleep(Duration::from_millis(20));
        }
        worker
            .join()
            .expect("backfill thread should not panic")
            .expect("backfill should succeed");

        assert!(
            writes_during_backfill >= 2,
            "le rattrapage devrait durer assez longtemps pour observer des ecritures concurrentes"
        );
        assert!(
            slowest < Duration::from_secs(1),
            "une ecriture concurrente a attendu {slowest:?} pendant le rattrapage"
        );
    }
}
