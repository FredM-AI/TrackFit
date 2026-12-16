//! Import des fichiers summary et rattachement aux tournois (M2-6, PRD §8.5).

use std::path::{Path, PathBuf};

use gr_parser_api::Room;
use gr_parser_winamax::WinamaxParser;
use gr_store::Store;

use crate::import::{file_size_and_mtime, now_ms, ImportFailure};
use crate::scan::discover_summary_files;

/// Rapport d'import des summaries (M2-6).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SummaryImportSummary {
    pub files_scanned: usize,
    pub files_attached: usize,
    pub files_failed: usize,
    pub failures: Vec<ImportFailure>,
}

/// Type des fichiers summary dans `import_files.kind` (schema M2-1).
const SUMMARY_KIND: &str = "SUMMARY";

/// Parse et rattache tous les fichiers summary trouves sous `roots` (M2-6) :
/// buy-in exact, statut `PROVISIONAL` -> `COMPLETE`, `tournament_entries`/
/// `tournament_bullets`. Le rattachement fonctionne quel que soit l'ordre
/// d'import par rapport aux mains (le tournoi est cree "provisoire" au besoin).
/// Un summary illisible ou imparsable n'interrompt pas le reste (PAR-15) : il
/// est consigne dans `failures`, sans etre persiste dans `import_errors`
/// (portee de M2-5, limitee aux mains).
#[must_use]
pub fn import_summaries(store: &Store, roots: &[PathBuf]) -> SummaryImportSummary {
    import_summary_files(store, roots, false)
}

/// Variante du watcher temps reel (M8-12) : ne traite que les summaries
/// nouveaux ou modifies depuis leur dernier traitement (taille ou date de
/// modification differente de celles enregistrees dans `import_files`),
/// pour ne pas reparser des centaines de fichiers toutes les 2 s. Un
/// summary illisible (ex. lu pendant que Winamax l'ecrit encore) est
/// retente des que le fichier change.
#[must_use]
pub fn import_new_or_changed_summaries(store: &Store, roots: &[PathBuf]) -> SummaryImportSummary {
    import_summary_files(store, roots, true)
}

fn import_summary_files(
    store: &Store,
    roots: &[PathBuf],
    only_new_or_changed: bool,
) -> SummaryImportSummary {
    let files = discover_summary_files(roots);
    let mut report = SummaryImportSummary {
        files_scanned: files.len(),
        ..SummaryImportSummary::default()
    };

    for path in files {
        let path_str = path.to_string_lossy().into_owned();
        let (size, mtime) = file_size_and_mtime(&path, now_ms());
        if only_new_or_changed
            && store
                .get_import_file_signature(&path_str, SUMMARY_KIND)
                .ok()
                .flatten()
                == Some((size, mtime))
        {
            continue;
        }

        let outcome = import_one_summary(store, &path);
        // Une erreur de lecture ou de parsing est liee au contenu du fichier :
        // on l'enregistre pour ne pas la retenter avant que le fichier change.
        // Une erreur de stockage (SQLite) est transitoire : pas
        // d'enregistrement, le passage suivant reessaiera.
        if !matches!(outcome, Err(SummaryFailure::Store(_))) {
            let _ = store.upsert_import_file(&path_str, SUMMARY_KIND, size, mtime, now_ms());
        }
        match outcome {
            Ok(()) => report.files_attached += 1,
            Err(failure) => {
                report.files_failed += 1;
                report.failures.push(ImportFailure {
                    file: path,
                    message: failure.message(),
                });
            }
        }
    }
    report
}

enum SummaryFailure {
    /// Fichier illisible ou summary imparsable.
    Content(String),
    /// Echec SQLite au rattachement.
    Store(String),
}

impl SummaryFailure {
    fn message(self) -> String {
        match self {
            SummaryFailure::Content(message) | SummaryFailure::Store(message) => message,
        }
    }
}

fn import_one_summary(store: &Store, path: &Path) -> Result<(), SummaryFailure> {
    let text = std::fs::read_to_string(path).map_err(|e| SummaryFailure::Content(e.to_string()))?;
    let summary =
        WinamaxParser::parse_summary(&text).map_err(|e| SummaryFailure::Content(e.to_string()))?;
    store
        .attach_summary(Room::Winamax, &summary)
        .map_err(|e| SummaryFailure::Store(e.to_string()))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::Path as StdPath;

    use gr_store::Store;

    use super::*;

    fn corpus_root() -> PathBuf {
        StdPath::new(env!("CARGO_MANIFEST_DIR")).join("../../fixtures/winamax")
    }

    fn open_store() -> (tempfile::TempDir, Store) {
        let dir = tempfile::tempdir().expect("temp dir");
        let store = Store::open(dir.path()).expect("store should open");
        (dir, store)
    }

    #[test]
    fn attaches_every_summary_of_the_committed_corpus_without_any_failure() {
        let (_dir, store) = open_store();
        let roots = vec![corpus_root()];
        let expected_files = discover_summary_files(&roots).len();
        assert!(expected_files > 0, "the fixtures corpus must not be empty");

        let report = import_summaries(&store, &roots);

        assert_eq!(report.files_scanned, expected_files);
        assert_eq!(report.files_attached, expected_files);
        assert_eq!(report.files_failed, 0);
        assert!(report.failures.is_empty());
    }

    #[test]
    fn reattaching_the_same_corpus_summaries_is_a_no_op() {
        let (_dir, store) = open_store();
        let roots = vec![corpus_root()];

        let _first = import_summaries(&store, &roots);
        let second = import_summaries(&store, &roots);

        assert_eq!(second.files_failed, 0);
        assert!(second.failures.is_empty());
    }

    const OBELISK_DIR: &str = "mtt/space-ko-3max-itm-reentry";
    const OBELISK_STEM: &str =
        "20260923_OBELISK - TRIDENT SPACE KO(1173012730)_real_holdem_no-limit";

    fn obelisk_fixture(suffix: &str) -> PathBuf {
        corpus_root()
            .join(OBELISK_DIR)
            .join(format!("{OBELISK_STEM}{suffix}.txt"))
    }

    fn tournament_status(store: &Store) -> Option<String> {
        store
            .writer()
            .query_row(
                "SELECT status FROM tournaments WHERE room_tournament_id = '1173012730'",
                [],
                |row| row.get(0),
            )
            .ok()
    }

    /// M8-12 : le watcher repasse toutes les 2 s ; un summary deja traite et
    /// inchange ne doit pas etre reparse, un summary modifie si.
    #[test]
    fn only_new_or_changed_summaries_are_attached_again() {
        let (_dir, store) = open_store();
        let roots_dir = tempfile::tempdir().expect("temp dir");
        let summary_path = roots_dir.path().join(format!("{OBELISK_STEM}_summary.txt"));
        std::fs::copy(obelisk_fixture("_summary"), &summary_path).expect("copy summary");
        let roots = vec![roots_dir.path().to_path_buf()];

        let first = import_new_or_changed_summaries(&store, &roots);
        assert_eq!((first.files_scanned, first.files_attached), (1, 1));

        let second = import_new_or_changed_summaries(&store, &roots);
        assert_eq!((second.files_scanned, second.files_attached), (1, 0));

        let mut text = std::fs::read_to_string(&summary_path).expect("read summary");
        text.push('\n');
        std::fs::write(&summary_path, text).expect("rewrite summary");
        let third = import_new_or_changed_summaries(&store, &roots);
        assert_eq!(
            third.files_attached, 1,
            "un summary modifie est rattache de nouveau"
        );
        assert_eq!(third.files_failed, 0);
    }

    /// M8-12 : un tournoi marque `INCOMPLETE` faute de summary (M2-6) est
    /// complete des que son summary est vu.
    #[test]
    fn a_tournament_marked_incomplete_is_completed_once_its_summary_appears() {
        let (_dir, store) = open_store();
        let roots_dir = tempfile::tempdir().expect("temp dir");
        std::fs::copy(
            obelisk_fixture(""),
            roots_dir.path().join(format!("{OBELISK_STEM}.txt")),
        )
        .expect("copy hands");
        let roots = vec![roots_dir.path().to_path_buf()];
        crate::run_import(&store, &roots, &crate::CancelToken::new(), |_| {})
            .expect("hands import should succeed");
        store
            .mark_stale_provisional_tournaments_incomplete(i64::MAX / 2, 24)
            .expect("mark incomplete");
        assert_eq!(tournament_status(&store).as_deref(), Some("INCOMPLETE"));

        std::fs::copy(
            obelisk_fixture("_summary"),
            roots_dir.path().join(format!("{OBELISK_STEM}_summary.txt")),
        )
        .expect("copy summary");
        let report = import_new_or_changed_summaries(&store, &roots);

        assert_eq!(report.files_attached, 1);
        assert_eq!(tournament_status(&store).as_deref(), Some("COMPLETE"));
    }

    /// Un summary encore en cours d'ecriture (imparsable) est retente des que
    /// le fichier change, sans etre reparse entre-temps.
    #[test]
    fn an_unparseable_summary_is_retried_only_once_it_changes() {
        let (_dir, store) = open_store();
        let roots_dir = tempfile::tempdir().expect("temp dir");
        let summary_path = roots_dir.path().join(format!("{OBELISK_STEM}_summary.txt"));
        std::fs::write(&summary_path, "Winamax Poker - Tournament summary : trunc").expect("write");
        let roots = vec![roots_dir.path().to_path_buf()];

        let first = import_new_or_changed_summaries(&store, &roots);
        assert_eq!(first.files_failed, 1);
        let second = import_new_or_changed_summaries(&store, &roots);
        assert_eq!((second.files_failed, second.files_attached), (0, 0));

        std::fs::copy(obelisk_fixture("_summary"), &summary_path).expect("complete summary");
        let third = import_new_or_changed_summaries(&store, &roots);
        assert_eq!(third.files_attached, 1);
    }
}
