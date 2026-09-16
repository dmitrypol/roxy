#[derive(Debug, PartialEq, Eq)]
pub(crate) struct CommandInfo {
    name: &'static str,
}

pub(crate) trait Command: Sync {
    fn info(&self) -> CommandInfo;
    fn name(&self) -> &'static str {
        self.info().name
    }
    fn execute(&self) -> bytes::Bytes;
}

include!(concat!(env!("OUT_DIR"), "/command_registry.rs"));

pub(crate) fn dispatch(name: &str) -> Option<bytes::Bytes> {
    COMMANDS
        .iter()
        .find(|command| command.name().eq_ignore_ascii_case(name))
        .map(|command| command.execute())
}

#[cfg(test)]
mod tests {
    #[test]
    fn generated_registry_contains_ping_and_stats() {
        use super::COMMANDS;
        assert_eq!(
            COMMANDS
                .iter()
                .map(|command| command.name())
                .collect::<Vec<_>>(),
            ["PING", "STATS"]
        );
    }
}
