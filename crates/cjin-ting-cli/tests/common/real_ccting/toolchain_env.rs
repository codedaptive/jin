#![cfg(unix)]
use std::{env, path::PathBuf};

pub fn toolchain_env() -> Vec<(&'static str, PathBuf)> {
    let original_home = env::var_os("HOME").map(PathBuf::from);
    let mut values = Vec::new();
    for (name, built, under_home) in [
        ("RUSTUP_HOME", option_env!("RUSTUP_HOME"), Some(".rustup")),
        ("CARGO_HOME", option_env!("CARGO_HOME"), Some(".cargo")),
        ("RUSTUP_TOOLCHAIN", option_env!("RUSTUP_TOOLCHAIN"), None),
    ] {
        if env::var_os(name).is_some() {
            continue;
        }
        if let Some(value) = built.map(PathBuf::from).or_else(|| Some(original_home.as_ref()?.join(under_home?))) {
            values.push((name, value));
        }
    }
    values
}
