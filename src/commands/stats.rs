use super::{Command, CommandInfo};

pub(crate) struct StatsCommand;
pub(crate) static COMMAND: StatsCommand = StatsCommand;

impl Command for StatsCommand {
    fn info(&self) -> CommandInfo {
        CommandInfo { name: "STATS" }
    }

    fn execute(&self) -> bytes::Bytes {
        let body = super::super::stats::Stats::snapshot().to_string();
        bytes::Bytes::from(format!("${}\r\n{}\r\n", body.len(), body))
    }
}

#[cfg(test)]
mod tests {
    use super::{Command, COMMAND};

    #[test]
    fn includes_proxy_statistics_in_command_response() {
        let response = String::from_utf8(COMMAND.execute().to_vec()).unwrap();
        assert!(response.contains("active_clients:"));
        assert!(response.contains("total_requests:"));
        assert!(response.contains("local_commands:"));
        assert!(response.contains("forwarded_requests:"));
        assert!(response.contains("upstream_failures:"));
        assert!(response.contains("uptime_seconds:"));
    }
}
