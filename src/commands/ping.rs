define_command!("PING", b"+PONG\r\n");

#[cfg(test)]
mod tests {
    use super::super::dispatch;
    use rstest::rstest;

    #[rstest]
    #[case("PING")]
    #[case("ping")]
    #[case("PiNg")]
    fn dispatches_ping_without_case_sensitivity(#[case] name: &str) {
        assert_eq!(dispatch(name), Some(bytes::Bytes::from_static(b"+PONG\r\n")));
    }

    #[test]
    fn leaves_unknown_commands_for_the_upstream() {
        assert_eq!(dispatch("GET"), None);
    }
}
