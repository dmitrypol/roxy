use super::{Command, CommandInfo};

pub(crate) struct InfoCommand;
pub(crate) static COMMAND: InfoCommand = InfoCommand;

impl Command for InfoCommand {
    fn info(&self) -> CommandInfo {
        CommandInfo { name: "INFO" }
    }

    fn execute(&self) -> bytes::Bytes {
        super::super::stats::info_response()
    }
}

#[cfg(test)]
mod tests {
    use super::{COMMAND, Command};

    #[test]
    fn includes_proxy_statistics_in_info_response() {
        let response = String::from_utf8(COMMAND.execute().to_vec()).unwrap();
        assert!(response.contains("active_clients:"));
        assert!(response.contains("total_requests:"));
        assert!(response.contains("local_commands:"));
        assert!(response.contains("forwarded_requests:"));
        assert!(response.contains("upstream_failures:"));
        assert!(response.contains("uptime_seconds:"));
    }
}
