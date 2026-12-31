// codechi:test zut
use super::config_chain::config_chain;
use std::path::{Path, PathBuf};

#[test]
fn config_chain_preserves_search_order_without_duplicates() {
    for (cwd, home, expected) in [
        ("/a/b/c", "/home/cargo", vec![
            "/a/b/c/.cargo/config.toml", "/a/b/c/.cargo/config",
            "/a/b/.cargo/config.toml", "/a/b/.cargo/config",
            "/a/.cargo/config.toml", "/a/.cargo/config",
            "/.cargo/config.toml", "/.cargo/config",
            "/home/cargo/config.toml", "/home/cargo/config",
        ]),
        ("/a/b", "/a/.cargo", vec![
            "/a/b/.cargo/config.toml", "/a/b/.cargo/config",
            "/a/.cargo/config.toml", "/a/.cargo/config",
            "/.cargo/config.toml", "/.cargo/config",
        ]),
        ("/", "/home/cargo", vec![
            "/.cargo/config.toml", "/.cargo/config",
            "/home/cargo/config.toml", "/home/cargo/config",
        ]),
    ] {
        assert_eq!(
            config_chain(Path::new(cwd), Path::new(home)),
            expected.into_iter().map(PathBuf::from).collect::<Vec<_>>(),
            "cwd={cwd}, home={home}"
        );
    }
}
