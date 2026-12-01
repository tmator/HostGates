//! Opt-in, bounded connection events. Never collect terminal contents or wire payloads.
use std::{
    collections::VecDeque,
    sync::{Mutex, OnceLock},
    time::Instant,
};

#[derive(Default)]
struct Journal {
    enabled: bool,
    started: Option<Instant>,
    entries: VecDeque<String>,
}
fn journal() -> &'static Mutex<Journal> {
    static JOURNAL: OnceLock<Mutex<Journal>> = OnceLock::new();
    JOURNAL.get_or_init(|| Mutex::new(Journal::default()))
}
pub fn enable(enabled: bool) {
    let mut log = journal().lock().unwrap_or_else(|e| e.into_inner());
    if log.enabled != enabled {
        log.entries.clear();
        log.started = enabled.then(Instant::now);
        log.enabled = enabled;
    }
}
/// Both labels must be supplied by the program, never by a remote peer or user.
pub fn record(protocol: &'static str, event: &'static str) {
    append(protocol, event);
}
fn append(protocol: &str, event: &str) {
    let mut log = journal().lock().unwrap_or_else(|e| e.into_inner());
    if !log.enabled {
        return;
    }
    let elapsed = log.started.map_or(0, |time| time.elapsed().as_millis());
    if log.entries.len() == 500 {
        log.entries.pop_front();
    }
    log.entries
        .push_back(format!("[{elapsed} ms] {protocol}: {event}"));
}
/// Only inspect typed I/O causes and code locations. Display strings can contain secrets.
pub fn failure(
    protocol: &'static str,
    error: &(dyn std::error::Error + 'static),
    location: &'static std::panic::Location<'static>,
) {
    let mut cause = Some(error);
    let mut kind = None;
    for _ in 0..16 {
        let Some(error) = cause else {
            break;
        };
        if let Some(io) = error.downcast_ref::<std::io::Error>() {
            kind = Some(io.kind());
        }
        cause = error.source();
    }
    let file = location
        .file()
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("unknown");
    append(
        protocol,
        &format!("Failure at {file}:{}; I/O={kind:?}", location.line()),
    );
}
pub fn clear() {
    journal()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .entries
        .clear();
}
pub fn report() -> String {
    let log = journal().lock().unwrap_or_else(|e| e.into_inner());
    format!(
        "HostGates {} / {} / {}\n{}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH,
        log.entries.iter().cloned().collect::<Vec<_>>().join("\n")
    )
}

pub fn ssh_code(code: ssh2::ErrorCode) {
    append("SSH", &format!("libssh2 error code {code:?}"));
}

pub fn spice_event(channel: i32, event: i32) {
    append("SPICE", &format!("Channel type={channel}; event={event}"));
}

pub fn process_exit(code: std::process::ExitStatus) {
    append("External client", &format!("Exit status: {code}"));
}
#[cfg(test)]
mod tests {
    #[test]
    fn bounded_opt_in_log_excludes_arbitrary_error_text() {
        super::enable(true);
        super::clear();
        let error = std::io::Error::other("password=synthetic-secret ticket=synthetic-ticket");
        super::failure("RDP", &error, std::panic::Location::caller());
        let report = super::report();
        assert!(report.contains("I/O=Some(Other)"));
        assert!(!report.contains("synthetic"));
        for _ in 0..600 {
            super::record("SSH", "Connection requested");
        }
        assert_eq!(super::journal().lock().expect("diagnostic test lock").entries.len(), 500);
        super::enable(false);
        super::record("SSH", "Ignored");
        assert!(super::journal().lock().expect("diagnostic test lock").entries.is_empty());
    }
}
