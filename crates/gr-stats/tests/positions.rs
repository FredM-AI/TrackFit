//! Positions a partir des blindes reellement postees (M9-3, PRD §10.4) :
//! bouton mort, siege du bouton non servi, blinde morte, CO a 4 joueurs.
//! Chaque motif reel a sa fixture anonymisee dans
//! `fixtures/winamax/edge-cases/` (R-FORMAT) et des cas DSL `hand!{}`.

// Seule une partie des helpers du DSL sert ici (chaque fichier de `tests/`
// est sa propre crate).
#[allow(dead_code)]
mod support;

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use gr_core::{ActionKind, HandRecord, Position};
use gr_parser_winamax::{split_hand_blocks, WinamaxParser};
use gr_stats::{assign_positions, compute_ats, compute_fsteal, compute_rsteal, StatFlag};

const OPP_ACT: StatFlag = StatFlag {
    opp: true,
    act: true,
};
const OPP_NO_ACT: StatFlag = StatFlag {
    opp: true,
    act: false,
};

fn fixtures_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/winamax")
}

fn hands_in(dir: &Path) -> Vec<HandRecord> {
    let mut out = Vec::new();
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            out.extend(hands_in(&path));
            continue;
        }
        let name = path.to_string_lossy();
        if !name.ends_with(".txt") || name.ends_with("_summary.txt") {
            continue;
        }
        let text = std::fs::read_to_string(&path).unwrap();
        let (blocks, _) = split_hand_blocks(&text);
        for block in blocks {
            out.push(WinamaxParser::parse_hand(block).unwrap());
        }
    }
    out
}

fn single_fixture_hand(edge_case: &str) -> HandRecord {
    let hands = hands_in(&fixtures_root().join("edge-cases").join(edge_case));
    assert_eq!(hands.len(), 1);
    hands.into_iter().next().unwrap()
}

fn by_pseudo(hand: &HandRecord) -> HashMap<String, Position> {
    let positions = assign_positions(hand);
    hand.seats
        .iter()
        .filter_map(|s| positions.get(&s.seat).map(|p| (s.pseudo.clone(), *p)))
        .collect()
}

fn poster(hand: &HandRecord, kind: ActionKind) -> Option<u8> {
    let pseudo = &hand.actions.iter().find(|a| a.kind == kind)?.pseudo;
    hand.seats
        .iter()
        .find(|s| &s.pseudo == pseudo)
        .map(|s| s.seat)
}

/// Siege du bouton vide (5 joueurs, bouton annonce au siege 5) : le bouton
/// virtuel est le siege avant la petite blinde.
#[test]
fn a_dead_button_on_an_empty_seat_uses_the_seat_before_the_small_blind() {
    let hand = single_fixture_hand("dead-button-empty-seat");
    let positions = assign_positions(&hand);
    assert_eq!(positions.len(), 5);
    assert_eq!(positions[&4], Position::Btn);
    assert_eq!(positions[&6], Position::Sb);
    assert_eq!(positions[&1], Position::Bb);
    assert_eq!(positions[&2], Position::Utg);
    assert_eq!(positions[&3], Position::Co);
    assert_eq!(by_pseudo(&hand)["Hero"], Position::Co);
}

/// Un joueur arrive a la table sur le siege du bouton : il ne paie pas
/// l'ante et ne recoit pas de cartes. Quatre joueurs servis : CO avant le
/// bouton virtuel.
#[test]
fn a_button_seat_not_dealt_in_is_skipped() {
    let hand = single_fixture_hand("button-seat-not-dealt-in");
    let pseudos = by_pseudo(&hand);
    assert_eq!(pseudos.len(), 4);
    assert!(!pseudos.contains_key("P0001"));
    assert_eq!(pseudos["P0004"], Position::Btn);
    assert_eq!(pseudos["Hero"], Position::Sb);
    assert_eq!(pseudos["P0002"], Position::Bb);
    assert_eq!(pseudos["P0003"], Position::Co);
}

/// Aucune petite blinde postee (bouton et petite blinde sur des sieges
/// vides) : personne n'est etiquete SB ; le siege avant la grosse blinde
/// est le bouton.
#[test]
fn a_dead_small_blind_labels_nobody_sb() {
    let hand = single_fixture_hand("dead-small-blind");
    let pseudos = by_pseudo(&hand);
    assert_eq!(pseudos.len(), 4);
    assert!(!pseudos.values().any(|p| *p == Position::Sb));
    assert_eq!(pseudos["P0003"], Position::Btn);
    assert_eq!(pseudos["P0001"], Position::Bb);
    assert_eq!(pseudos["Hero"], Position::Utg);
    assert_eq!(pseudos["P0002"], Position::Co);
}

/// Bouton servi mais petite blinde absente : la grosse blinde n'est plus
/// etiquetee SB (M4-8).
#[test]
fn the_big_blind_is_never_labelled_sb_when_the_small_blind_is_dead() {
    let mut hand = hand! {
        seats: [(1, "P1", 1000), (2, "P2", 1000), (3, "P3", 1000), (4, "P4", 1000), (5, "P5", 1000)],
        button: 1,
        sb: 10, bb: 20, ante: 0,
        preflop: [support::fold("P3"), support::fold("P4"), support::fold("P5")],
    };
    // Le joueur de la petite blinde (siege 2) vient d'etre elimine : la
    // grosse blinde (P3) est postee, la petite blinde est morte.
    hand.seats.retain(|s| s.seat != 2);
    hand.actions.retain(|a| a.pseudo != "P2");

    let pseudos = by_pseudo(&hand);
    assert_eq!(pseudos["P1"], Position::Btn);
    assert_eq!(pseudos["P3"], Position::Bb);
    assert_eq!(pseudos["P4"], Position::Utg);
    assert_eq!(pseudos["P5"], Position::Co);
    assert!(!pseudos.values().any(|p| *p == Position::Sb));
}

/// Decision de Frederic (17/12, alignement PokerTracker/HM3) : a 4 joueurs,
/// le siege avant le bouton est CO ; il peut tenter un steal, et les
/// blindes defendent.
#[test]
fn four_handed_the_seat_before_the_button_is_co_and_can_steal() {
    let hand = hand! {
        seats: [(1, "P1", 1000), (2, "P2", 1000), (3, "P3", 1000), (4, "P4", 1000)],
        button: 1,
        sb: 10, bb: 20, ante: 0,
        preflop: [
            support::raise("P4", 50), support::fold("P1"),
            support::fold("P2"), support::raise("P3", 150),
        ],
    };
    assert_eq!(by_pseudo(&hand)["P4"], Position::Co);
    assert_eq!(compute_ats(&hand, "P4"), OPP_ACT);
    assert_eq!(compute_fsteal(&hand, "P2"), OPP_ACT);
    assert_eq!(compute_rsteal(&hand, "P3"), OPP_ACT);
    assert_eq!(compute_fsteal(&hand, "P3"), OPP_NO_ACT);
}

/// Tout le corpus : chaque joueur servi a une position, et quand le bouton
/// est servi et la petite blinde postee, le calcul par les blindes retombe
/// exactement sur le bouton annonce (aucun changement pour les mains
/// normales).
#[test]
fn every_dealt_in_player_of_the_corpus_has_a_position_consistent_with_the_blinds() {
    let hands = hands_in(&fixtures_root());
    assert!(hands.len() > 1000);
    for hand in &hands {
        let positions = assign_positions(hand);
        let dealt = hand.seats.iter().filter(|s| s.dealt_in).count();
        assert_eq!(positions.len(), dealt, "{}", hand.room_hand_id);

        let button_dealt = hand
            .seats
            .iter()
            .any(|s| s.dealt_in && s.seat == hand.button_seat);
        if let (true, Some(sb), Some(bb)) = (
            button_dealt,
            poster(hand, ActionKind::PostSmallBlind),
            poster(hand, ActionKind::PostBigBlind),
        ) {
            assert_eq!(
                positions[&hand.button_seat],
                Position::Btn,
                "{}",
                hand.room_hand_id
            );
            assert_eq!(positions[&bb], Position::Bb, "{}", hand.room_hand_id);
            if dealt > 2 {
                assert_eq!(positions[&sb], Position::Sb, "{}", hand.room_hand_id);
            }
        }
    }
}
