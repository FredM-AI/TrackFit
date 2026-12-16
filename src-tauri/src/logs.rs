//! Logs applicatifs (M2-5, PRD D32, architecture `tracing`/`tracing-subscriber`/`tracing-appender`) :
//! fichier tournant quotidien dans `<data_dir>/logs/`, retention glissante de
//! 30 jours purgee au demarrage.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use tracing_appender::non_blocking::WorkerGuard;

const RETENTION_DAYS: u64 = 30;
const LOG_FILE_PREFIX: &str = "graphite.log";

#[must_use]
pub fn log_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("logs")
}

/// Initialise la journalisation globale (M2-5, corrigee en M8-7) : fichier
/// tournant quotidien dans `<data_dir>/logs/` (plus la console en debug),
/// niveau INFO, et pont `log` -> `tracing` pour que les macros `log::` de
/// Tauri et des dependances arrivent dans le meme fichier. Purge les
/// fichiers de plus de 30 jours. A appeler une seule fois, au demarrage ; le
/// `WorkerGuard` renvoye doit rester vivant tant que l'application tourne
/// (il vide le tampon non-bloquant a sa destruction).
///
/// Avant M8-7, seul un subscriber `tracing` etait installe alors que le code
/// journalisait avec `log::`, sans pont : le fichier restait vide.
///
/// # Errors
/// Renvoie une erreur E/S si `<data_dir>/logs/` ne peut pas etre cree ou
/// parcouru.
pub fn init(data_dir: &Path) -> std::io::Result<WorkerGuard> {
    let dir = log_dir(data_dir);
    std::fs::create_dir_all(&dir)?;
    prune_old_logs(&dir, RETENTION_DAYS, SystemTime::now())?;

    let (subscriber, guard) = build_subscriber(&dir, cfg!(debug_assertions));
    // Deja installes (ex. tests unitaires) : on ignore plutot que paniquer.
    let _ = tracing_log::LogTracer::init_with_filter(tracing_log::log::LevelFilter::Info);
    let _ = tracing::subscriber::set_global_default(subscriber);

    Ok(guard)
}

/// Subscriber INFO vers le fichier tournant quotidien de `dir`, plus la
/// sortie d'erreur standard si `also_stderr` (console de `just dev`).
fn build_subscriber(
    dir: &Path,
    also_stderr: bool,
) -> (impl tracing::Subscriber + Send + Sync, WorkerGuard) {
    use tracing_subscriber::filter::LevelFilter;
    use tracing_subscriber::layer::SubscriberExt;

    let appender = tracing_appender::rolling::daily(dir, LOG_FILE_PREFIX);
    let (non_blocking, guard) = tracing_appender::non_blocking(appender);
    let file_layer = tracing_subscriber::fmt::layer()
        .with_writer(non_blocking)
        .with_ansi(false);
    let stderr_layer =
        also_stderr.then(|| tracing_subscriber::fmt::layer().with_writer(std::io::stderr));
    let subscriber = tracing_subscriber::registry()
        .with(file_layer)
        .with(stderr_layer)
        .with(LevelFilter::INFO);
    (subscriber, guard)
}

/// Supprime les fichiers de `dir` dont la derniere modification remonte a
/// plus de `retention_days` jours. `now` est un parametre (plutot que
/// `SystemTime::now()` en dur) pour rester testable de maniere deterministe.
///
/// # Errors
/// Renvoie une erreur E/S si `dir` existe mais ne peut pas etre parcouru
/// (un dossier absent n'est pas une erreur : rien a purger).
pub fn prune_old_logs(dir: &Path, retention_days: u64, now: SystemTime) -> std::io::Result<usize> {
    let cutoff = now
        .checked_sub(Duration::from_secs(
            retention_days.saturating_mul(24 * 3600),
        ))
        .unwrap_or(SystemTime::UNIX_EPOCH);

    let entries = match std::fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(0),
        Err(e) => return Err(e),
    };

    let mut removed = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        let Ok(modified) = metadata.modified() else {
            continue;
        };
        if modified < cutoff && std::fs::remove_file(&path).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn touch_with_age(path: &Path, age: Duration) {
        let file = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(path)
            .expect("create log fixture file");
        let mtime = SystemTime::now()
            .checked_sub(age)
            .expect("age should not underflow SystemTime");
        file.set_modified(mtime).expect("set mtime");
    }

    #[test]
    fn removes_only_files_older_than_the_retention_window() {
        let dir = tempfile::tempdir().expect("temp dir");
        let old = dir.path().join("graphite.log.2020-01-01");
        let recent = dir.path().join("graphite.log.2026-09-28");
        touch_with_age(&old, Duration::from_secs(40 * 24 * 3600));
        touch_with_age(&recent, Duration::from_secs(2 * 24 * 3600));

        let removed = prune_old_logs(dir.path(), RETENTION_DAYS, SystemTime::now())
            .expect("prune should succeed");

        assert_eq!(removed, 1);
        assert!(!old.exists());
        assert!(recent.exists());
    }

    #[test]
    fn does_nothing_on_a_missing_directory() {
        let dir = tempfile::tempdir().expect("temp dir");
        let missing = dir.path().join("does-not-exist");
        let removed = prune_old_logs(&missing, RETENTION_DAYS, SystemTime::now())
            .expect("a missing directory should not be an error");
        assert_eq!(removed, 0);
    }

    #[test]
    fn keeps_everything_when_nothing_is_old_enough() {
        let dir = tempfile::tempdir().expect("temp dir");
        let recent = dir.path().join("graphite.log.today");
        touch_with_age(&recent, Duration::from_secs(3600));

        let removed = prune_old_logs(dir.path(), RETENTION_DAYS, SystemTime::now())
            .expect("prune should succeed");

        assert_eq!(removed, 0);
        assert!(recent.exists());
    }

    fn read_all_logs(dir: &Path) -> String {
        let mut text = String::new();
        for entry in std::fs::read_dir(dir).expect("log dir should exist") {
            let path = entry.expect("dir entry").path();
            text.push_str(&std::fs::read_to_string(path).expect("log file should be readable"));
        }
        text
    }

    /// M8-7 (16/12) : les evenements `tracing` ET les macros `log::` (Tauri,
    /// dependances) doivent arriver dans le fichier du jour, au niveau INFO.
    #[test]
    fn info_events_and_log_records_reach_the_daily_file() {
        let dir = tempfile::tempdir().expect("temp dir");
        let (subscriber, guard) = build_subscriber(dir.path(), false);
        let _ = tracing_log::LogTracer::init_with_filter(tracing_log::log::LevelFilter::Info);

        tracing::subscriber::with_default(subscriber, || {
            tracing::info!("m8-7 tracing line");
            tracing_log::log::warn!("m8-7 log crate line");
            tracing::debug!("m8-7 debug line");
        });
        drop(guard); // vide le tampon non-bloquant

        let text = read_all_logs(dir.path());
        assert!(text.contains("m8-7 tracing line"), "contenu : {text}");
        assert!(text.contains("m8-7 log crate line"), "contenu : {text}");
        assert!(
            !text.contains("m8-7 debug line"),
            "le niveau DEBUG est filtre"
        );
    }

    #[test]
    fn log_dir_is_a_logs_subfolder_of_the_data_dir() {
        let data_dir = Path::new("C:/graphite-data");
        assert_eq!(log_dir(data_dir), data_dir.join("logs"));
    }
}
