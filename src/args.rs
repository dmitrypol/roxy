use clap::Parser;
use getset::Getters;

use crate::config::CONFIG_FILE;

#[derive(Debug, Getters, Parser, PartialEq, Eq)]
pub struct RoxyServerArgs {
    #[arg(value_name = "CONFIG", default_value = CONFIG_FILE)]
    #[getset(get = "pub")]
    config: String,
}

#[derive(Debug, Getters, Parser, PartialEq, Eq)]
#[command(name = "roxy-cli")]
pub struct RoxyCliArgs {
    #[arg(short = 'H', long, default_value = "127.0.0.1")]
    #[getset(get = "pub")]
    host: String,
    #[arg(short, long, default_value_t = 1234)]
    #[getset(get = "pub")]
    port: u16,
}

#[cfg(test)]
mod tests {
    use super::{RoxyCliArgs, RoxyServerArgs};
    use clap::Parser;

    #[test]
    fn parses_an_optional_config_path_and_defaults_to_config_toml() {
        assert_eq!(
            RoxyServerArgs::try_parse_from(["roxy-server"])
                .unwrap()
                .config(),
            "config.toml"
        );
        assert_eq!(
            RoxyServerArgs::try_parse_from(["roxy-server", "tmp/config.toml"])
                .unwrap()
                .config(),
            "tmp/config.toml"
        );
    }

    #[test]
    fn parses_cli_port_and_defaults_to_proxy_port() {
        let defaults = RoxyCliArgs::try_parse_from(["roxy-cli"]).unwrap();
        assert_eq!(defaults.host(), "127.0.0.1");
        assert_eq!(*defaults.port(), 1234);
        assert_eq!(
            RoxyCliArgs::try_parse_from(["roxy-cli", "--host", "localhost", "--port", "4321"])
                .unwrap(),
            RoxyCliArgs {
                host: "localhost".to_owned(),
                port: 4321,
            }
        );
        assert_eq!(
            *RoxyCliArgs::try_parse_from(["roxy-cli", "--port", "4321"])
                .unwrap()
                .port(),
            4321
        );
    }
}
