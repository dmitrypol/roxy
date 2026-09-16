use getset::Getters;
use serde::Deserialize;
use std::{fs, io, net::SocketAddr, path::Path};

pub const CONFIG_FILE: &str = "config.toml";

#[derive(Debug, Deserialize, Getters, PartialEq, Eq)]
pub struct Config {
    #[getset(get = "pub")]
    listen: SocketAddr,
    #[getset(get = "pub")]
    upstream: SocketAddr,
    #[getset(get = "pub")]
    monitor: SocketAddr,
}

pub fn load_config(path: impl AsRef<Path>) -> io::Result<Config> {
    let path = path.as_ref();
    let text = fs::read_to_string(path).map_err(|error| {
        io::Error::new(
            error.kind(),
            format!("could not read configuration {}: {error}", path.display()),
        )
    })?;
    toml::from_str(&text).map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
}

pub fn load_current_config() -> io::Result<Config> {
    load_config(CONFIG_FILE)
}

#[cfg(test)]
mod tests {
    use super::{Config, load_config};

    #[test]
    fn loads_a_valid_server_configuration() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        std::fs::write(
            &path,
            "listen = \"127.0.0.1:1234\"\nupstream = \"127.0.0.1:6379\"\nmonitor = \"127.0.0.1:8080\"\n",
        )
        .unwrap();
        assert_eq!(
            load_config(&path).unwrap(),
            Config {
                listen: "127.0.0.1:1234".parse().unwrap(),
                upstream: "127.0.0.1:6379".parse().unwrap(),
                monitor: "127.0.0.1:8080".parse().unwrap(),
            }
        );
        let config = load_config(&path).unwrap();
        assert_eq!(*config.listen(), "127.0.0.1:1234".parse().unwrap());
        assert_eq!(*config.upstream(), "127.0.0.1:6379".parse().unwrap());
        assert_eq!(*config.monitor(), "127.0.0.1:8080".parse().unwrap());
    }

    #[test]
    fn rejects_an_invalid_socket_address() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        std::fs::write(
            &path,
            "listen = \"bad\"\nupstream = \"127.0.0.1:6379\"\nmonitor = \"127.0.0.1:8080\"\n",
        )
        .unwrap();
        assert!(
            load_config(&path)
                .unwrap_err()
                .to_string()
                .contains("listen")
        );
    }

    #[test]
    fn requires_monitor_address() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("config.toml");
        std::fs::write(
            &path,
            "listen = \"127.0.0.1:1234\"\nupstream = \"127.0.0.1:6379\"\n",
        )
        .unwrap();
        assert!(load_config(&path).is_err());
    }
}
