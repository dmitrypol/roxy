#[derive(Debug, PartialEq, Eq)]
pub(crate) struct CommandInfo {
    name: &'static str,
}

pub(crate) trait Command: Sync {
    fn info(&self) -> CommandInfo;
    fn execute(&self) -> bytes::Bytes;
}

// Simple commands only need immutable metadata and a fixed RESP response.
// One shared type can implement the trait for all of those commands.
pub(crate) struct StaticCommand {
    name: &'static str,
    response: bytes::Bytes,
}

// Cloning Bytes is cheap, so each dispatch can return the stored response
// without rebuilding or re-encoding it.
impl Command for StaticCommand {
    fn info(&self) -> CommandInfo {
        CommandInfo { name: self.name }
    }

    fn execute(&self) -> bytes::Bytes {
        self.response.clone()
    }
}

// Each command module invokes this macro once. It creates the module's
// `COMMAND` value, which build.rs later adds to the generated registry.
// The macro supplies the repetitive trait implementation data once, while
// `$crate` keeps the generated type path correct from any command module.
macro_rules! define_command {
    ($name:literal, $response:expr) => {
        pub(crate) static COMMAND: $crate::commands::StaticCommand =
            $crate::commands::StaticCommand {
                name: $name,
                response: bytes::Bytes::from_static($response),
            };
    };
}

include!(concat!(env!("OUT_DIR"), "/command_registry.rs"));

pub(crate) fn dispatch(name: &str) -> Option<bytes::Bytes> {
    COMMANDS
        .iter()
        .find(|command| command.info().name.eq_ignore_ascii_case(name))
        .map(|command| command.execute())
}

#[cfg(test)]
mod tests {
    use super::Command;

    define_command!("TEST", b"+OK\r\n");

    #[test]
    fn macro_defines_a_static_command() {
        assert_eq!(COMMAND.info().name, "TEST");
        assert_eq!(COMMAND.execute(), bytes::Bytes::from_static(b"+OK\r\n"));
    }

    #[test]
    fn generated_registry_contains_ping_and_stats() {
        use super::COMMANDS;
        assert_eq!(
            COMMANDS
                .iter()
                .map(|command| command.info().name)
                .collect::<Vec<_>>(),
            ["PING", "STATS"]
        );
    }
}
