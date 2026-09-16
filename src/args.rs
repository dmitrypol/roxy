use clap::Parser;

use crate::CONFIG_FILE;

#[derive(Debug, Parser)]
pub struct RoxyArgs {
    #[arg(value_name = "CONFIG", default_value = CONFIG_FILE)]
    pub config: String,
}

#[cfg(test)]
mod tests {
    use super::RoxyArgs;
    use clap::Parser;

    #[test]
    fn parses_an_optional_config_path_and_defaults_to_config_toml() {
        assert_eq!(
            RoxyArgs::try_parse_from(["roxy-server"]).unwrap().config,
            "config.toml"
        );
        assert_eq!(
            RoxyArgs::try_parse_from(["roxy-server", "tmp/config.toml"])
                .unwrap()
                .config,
            "tmp/config.toml"
        );
    }
}
