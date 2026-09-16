use bytes::Bytes;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

static START_TIME: OnceLock<Instant> = OnceLock::new();
static ACTIVE_CLIENTS: AtomicU64 = AtomicU64::new(0);
static TOTAL_REQUESTS: AtomicU64 = AtomicU64::new(0);
static LOCAL_COMMANDS: AtomicU64 = AtomicU64::new(0);
static FORWARDED_REQUESTS: AtomicU64 = AtomicU64::new(0);
static UPSTREAM_FAILURES: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct StatsSnapshot {
    pub(crate) uptime_seconds: u64,
    pub(crate) active_clients: u64,
    pub(crate) total_requests: u64,
    pub(crate) local_commands: u64,
    pub(crate) forwarded_requests: u64,
    pub(crate) upstream_failures: u64,
}

pub(crate) struct Stats;

impl Stats {
    pub(crate) fn initialize() {
        let _ = START_TIME.set(Instant::now());
    }

    pub(crate) fn snapshot() -> StatsSnapshot {
        StatsSnapshot {
            uptime_seconds: START_TIME.get_or_init(Instant::now).elapsed().as_secs(),
            active_clients: ACTIVE_CLIENTS.load(Ordering::Relaxed),
            total_requests: TOTAL_REQUESTS.load(Ordering::Relaxed),
            local_commands: LOCAL_COMMANDS.load(Ordering::Relaxed),
            forwarded_requests: FORWARDED_REQUESTS.load(Ordering::Relaxed),
            upstream_failures: UPSTREAM_FAILURES.load(Ordering::Relaxed),
        }
    }

    pub(crate) fn record_request() {
        TOTAL_REQUESTS.fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn record_local_command() {
        LOCAL_COMMANDS.fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn record_forwarded_request() {
        FORWARDED_REQUESTS.fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn record_upstream_failure() {
        UPSTREAM_FAILURES.fetch_add(1, Ordering::Relaxed);
    }
}

pub(crate) struct ClientGuard;

impl ClientGuard {
    pub(crate) fn new() -> Self {
        ACTIVE_CLIENTS.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for ClientGuard {
    fn drop(&mut self) {
        ACTIVE_CLIENTS.fetch_sub(1, Ordering::Relaxed);
    }
}

pub(crate) fn stats_response() -> Bytes {
    let stats = Stats::snapshot();
    let body = format!(
        "# Roxy Stats\r\nuptime_seconds:{}\r\nactive_clients:{}\r\ntotal_requests:{}\r\nlocal_commands:{}\r\nforwarded_requests:{}\r\nupstream_failures:{}\r\n",
        stats.uptime_seconds,
        stats.active_clients,
        stats.total_requests,
        stats.local_commands,
        stats.forwarded_requests,
        stats.upstream_failures,
    );
    Bytes::from(format!("${}\r\n{}\r\n", body.len(), body))
}

#[cfg(test)]
mod tests {
    use super::{ClientGuard, Stats};

    #[test]
    fn tracks_active_clients_for_guard_lifetime() {
        let before = Stats::snapshot().active_clients;
        let guard = ClientGuard::new();
        assert_eq!(Stats::snapshot().active_clients, before + 1);
        drop(guard);
        assert_eq!(Stats::snapshot().active_clients, before);
    }

    #[test]
    fn tracks_requests_and_upstream_failures() {
        let before = Stats::snapshot();
        Stats::record_request();
        Stats::record_local_command();
        Stats::record_request();
        Stats::record_forwarded_request();
        Stats::record_upstream_failure();
        let after = Stats::snapshot();
        assert_eq!(after.total_requests - before.total_requests, 2);
        assert_eq!(after.local_commands - before.local_commands, 1);
        assert_eq!(after.forwarded_requests - before.forwarded_requests, 1);
        assert_eq!(after.upstream_failures - before.upstream_failures, 1);
    }
}
