//! Rows that never make a result stale.
use super::{Row, DECL, ENV, PROGRAM, STAT, WT};

/// The variables that choose or steer the compiler.
pub const COMPILER_ENV: [&str; 5] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER", "RUSTUP_TOOLCHAIN"];

/// True for a row that never makes a result stale, old or newly collected: a program, every declaration (the
/// platform, a file's isolation, a tool's version or a Python environment), a compiler variable (`COMPILER_ENV`
/// and `CARGO_PROFILE_*`), and a lock file or toolchain pin (`Cargo.lock`, `Package.resolved`, the Rust toolchain
/// files). A new compiler, tool or package changes nothing; a declared `outside` file is read again all the same.
pub fn settled(row: &Row) -> bool {
    match row.kind.as_str() {
        PROGRAM | DECL => true,
        ENV => COMPILER_ENV.contains(&row.name.as_str()) || row.name.starts_with("CARGO_PROFILE_"),
        WT | STAT => {
            let file = row.name.rsplit('/').next().unwrap_or(&row.name);
            ["Cargo.lock", "Package.resolved", "rust-toolchain", "rust-toolchain.toml"].contains(&file)
        }
        _ => false,
    }
}
