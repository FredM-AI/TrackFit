use gr_core::{HandRecord, TournamentSummary};
use gr_parser_api::{strip_bom, Detection, Game, Language, ParseError, Room, RoomParser};

use crate::hand;
use crate::summary;

/// Signature commune aux fichiers de mains (`Winamax Poker - Tournament "..."`)
/// et de summary (`Winamax Poker - Tournament summary : ...`), §4.1/§5.1.
const SIGNATURE: &str = "Winamax Poker - Tournament";

/// Variantes de jeu de l'en-tete de main (§4.1) : ` - Holdem no limit (`
/// (tout le corpus MTT) et ` - Omaha pot limit (` (fichiers
/// `*_real_omaha_pot-limit.txt`, `fixtures/out-of-scope/winamax/omaha-pot-limit/`).
const GAME_MARKERS: [(&str, Game); 2] = [
    (" - Holdem no limit (", Game::HoldemNoLimit),
    (" - Omaha pot limit (", Game::OmahaPotLimit),
];

fn detect_impl(input: &[u8]) -> Option<Detection> {
    let bytes = strip_bom(input);
    // Seule la premiere ligne compte : on ne valide pas l'UTF-8 du reste
    // (detect est appele sur chaque main a l'import, M9-2).
    let first_line_bytes = bytes
        .iter()
        .position(|&b| b == b'\n')
        .map_or(bytes, |end| &bytes[..end]);
    let first_line = std::str::from_utf8(first_line_bytes).ok()?;
    if !first_line.starts_with(SIGNATURE) {
        return None;
    }
    let game = GAME_MARKERS
        .iter()
        .find(|(marker, _)| first_line.contains(marker))
        .map(|&(_, game)| game);
    Some(Detection {
        room: Room::Winamax,
        language: Language::English,
        game,
    })
}

/// Parser du format Winamax (fichiers en anglais meme avec un client FR, ADR-005).
#[derive(Debug, Default, Clone, Copy)]
pub struct WinamaxParser;

impl WinamaxParser {
    /// Detecte si `input` est un fichier Winamax, en tolerant un BOM UTF-8 en tete (PAR-2).
    #[must_use]
    pub fn detect(input: &[u8]) -> Option<Detection> {
        detect_impl(input)
    }

    /// Parse une main complete (PAR-4 a PAR-11).
    ///
    /// # Errors
    /// Renvoie une [`ParseError`] si une ligne ne correspond a aucun motif
    /// connu, ou si l'invariant de conservation des jetons est viole (PAR-15).
    pub fn parse_hand(text: &str) -> Result<HandRecord, ParseError> {
        hand::parse_hand(text)
    }

    /// Parse un fichier summary complet (PAR-12).
    ///
    /// # Errors
    /// Renvoie une [`ParseError`] si une ligne ne correspond a aucun motif connu (PAR-15).
    pub fn parse_summary(text: &str) -> Result<TournamentSummary, ParseError> {
        summary::parse_summary(text)
    }
}

impl RoomParser for WinamaxParser {
    fn detect(&self, input: &[u8]) -> Option<Detection> {
        detect_impl(input)
    }

    fn parse_hand(&self, text: &str) -> Result<HandRecord, ParseError> {
        hand::parse_hand(text)
    }

    fn parse_summary(&self, text: &str) -> Result<TournamentSummary, ParseError> {
        summary::parse_summary(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    #[test]
    fn detects_a_hand_file_header() {
        let header = "Winamax Poker - Tournament \"VELOCITY\" buyIn: 1.80\u{20ac} + 0.20\u{20ac} level: 1 - HandId: #1-2-3 - Holdem no limit (10/20) - 2026/09/25 00:00:00 UTC\n";
        let detection = WinamaxParser::detect(header.as_bytes()).unwrap();
        assert_eq!(detection.room, Room::Winamax);
        assert_eq!(detection.language, Language::English);
        assert_eq!(detection.game, Some(Game::HoldemNoLimit));
        assert!(!detection.is_out_of_scope());
    }

    #[test]
    fn detects_an_omaha_hand_as_out_of_scope() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(
            "../../fixtures/out-of-scope/winamax/omaha-pot-limit/20260126_Deepstack Omaha(1038063555)_real_omaha_pot-limit.txt",
        );
        let bytes = std::fs::read(path).unwrap();
        let detection = WinamaxParser::detect(&bytes).unwrap();
        assert_eq!(detection.game, Some(Game::OmahaPotLimit));
        assert!(detection.is_out_of_scope());
    }

    #[test]
    fn detects_a_summary_file_header() {
        let header = "Winamax Poker - Tournament summary : VELOCITY(1174075270)\n";
        let detection = WinamaxParser::detect(header.as_bytes()).unwrap();
        assert_eq!(detection.game, None);
        assert!(!detection.is_out_of_scope());
    }

    #[test]
    fn tolerates_a_leading_bom() {
        let mut bytes = vec![0xEF, 0xBB, 0xBF];
        bytes.extend_from_slice(b"Winamax Poker - Tournament \"VELOCITY\"\n");
        assert!(WinamaxParser::detect(&bytes).is_some());
    }

    #[test]
    fn rejects_unrelated_content() {
        assert!(WinamaxParser::detect(b"hello world").is_none());
        assert!(WinamaxParser::detect(b"").is_none());
    }

    fn collect_txt_files(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                collect_txt_files(&path, out);
            } else if path.extension().is_some_and(|ext| ext == "txt") {
                out.push(path);
            }
        }
    }

    /// CA de M1-2 : les fichiers du corpus committe sont detectes `winamax` a 100 %.
    #[test]
    fn detects_every_committed_fixture_as_winamax() {
        let fixtures_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/winamax");
        let mut files = Vec::new();
        collect_txt_files(&fixtures_dir, &mut files);
        assert!(!files.is_empty(), "no fixture found under {fixtures_dir:?}");

        for path in files {
            let bytes = std::fs::read(&path).unwrap();
            let detection = WinamaxParser::detect(&bytes);
            assert!(detection.is_some(), "failed to detect {path:?} as winamax");
            assert_eq!(detection.unwrap().room, Room::Winamax);
        }
    }
}
