use std::{fs, path::Path};

pub fn interpreter() -> String {
    std::env::var_os("PATH")
        .and_then(|path| std::env::split_paths(&path).map(|dir| dir.join("pytest")).find(|file| file.is_file()))
        .and_then(|pytest| fs::read_to_string(pytest).ok())
        .and_then(|script| script.lines().next().and_then(|line| line.strip_prefix("#!")).map(|line| line.trim().to_string()))
        .filter(|program| Path::new(program).is_file())
        .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.to_string())
}
