use super::{Row, DECL, PROGRAM, STAT, WT};

/// The variables that choose or steer the compiler.
pub const COMPILER_ENV: [&str; 5] = ["RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER", "RUSTUP_TOOLCHAIN"];

pub fn settled(row: &Row) -> bool {
    match row.kind.as_str() {
        PROGRAM | DECL => true,
        WT | STAT => {
            let file = row.name.rsplit('/').next().unwrap_or(&row.name);
            ["Cargo.lock", "Package.resolved", "rust-toolchain", "rust-toolchain.toml"].contains(&file)
        }
        _ => false,
    }
}
