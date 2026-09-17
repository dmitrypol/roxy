use std::fmt::{self, Display, Formatter};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

static START_TIME: OnceLock<Instant> = OnceLock::new();
static ACTIVE_CLIENTS: AtomicU64 = AtomicU64::new(0);
static TOTAL_REQUESTS: AtomicU64 = AtomicU64::new(0);
static LOCAL_COMMANDS: AtomicU64 = AtomicU64::new(0);
static FORWARDED_REQUESTS: AtomicU64 = AtomicU64::new(0);
static UPSTREAM_FAILURES: AtomicU64 = AtomicU64::new(0);

#[derive(Clone, Copy, Debug, Default, serde::Serialize)]
pub(crate) struct StatsSnapshot {
    pub(crate) uptime_seconds: u64,
    pub(crate) active_clients: u64,
    pub(crate) total_requests: u64,
    pub(crate) local_commands: u64,
    pub(crate) forwarded_requests: u64,
    pub(crate) upstream_failures: u64,
}

impl Display for StatsSnapshot {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "# Roxy Stats\r\nuptime_seconds:{}\r\nactive_clients:{}\r\ntotal_requests:{}\r\nlocal_commands:{}\r\nforwarded_requests:{}\r\nupstream_failures:{}\r\n",
            self.uptime_seconds,
            self.active_clients,
            self.total_requests,
            self.local_commands,
            self.forwarded_requests,
            self.upstream_failures,
        )
    }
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

#[cfg(test)]
mod tests {
    use super::{ClientGuard, Stats, StatsSnapshot};

    #[test]
    fn displays_all_statistics() {
        let text = StatsSnapshot {
            uptime_seconds: 1,
            active_clients: 2,
            total_requests: 3,
            local_commands: 4,
            forwarded_requests: 5,
            upstream_failures: 6,
        }
        .to_string();
        assert!(text.contains("uptime_seconds:1"));
        assert!(text.contains("active_clients:2"));
        assert!(text.contains("total_requests:3"));
        assert!(text.contains("local_commands:4"));
        assert!(text.contains("forwarded_requests:5"));
        assert!(text.contains("upstream_failures:6"));
    }

    #[test]
    fn serializes_statistics_as_json() {
        let json = serde_json::to_string(&Stats::snapshot()).unwrap();
        assert!(json.contains("\"uptime_seconds\":"));
        assert!(json.contains("\"active_clients\":"));
    }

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
