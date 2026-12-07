//! Reads a check's `platforms`: the platforms that must each have a proof of their own (spec s4).

use toml::de::DeTable;

use crate::as_strings::as_strings;
use crate::value_error::ValueError;

/// Rust's `std::env::consts::OS` values: the os half of a platform name as receipts writes it.
const OSES: &[&str] = &[
    "linux", "macos", "ios", "tvos", "watchos", "visionos", "freebsd", "dragonfly", "netbsd", "openbsd", "solaris",
    "illumos", "android", "windows", "haiku", "hurd", "aix", "fuchsia", "redox", "wasi", "emscripten", "nto",
    "vxworks", "espidf", "horizon", "l4re", "cygwin",
];

/// Rust's `std::env::consts::ARCH` values with `aarch64` written `arm64`, as receipts writes the arch half.
const ARCHES: &[&str] = &[
    "x86", "x86_64", "arm", "arm64", "m68k", "mips", "mips32r6", "mips64", "mips64r6", "csky", "powerpc",
    "powerpc64", "riscv32", "riscv64", "s390x", "sparc", "sparc64", "hexagon", "loongarch64", "wasm32", "wasm64",
    "bpf", "avr", "msp430", "xtensa", "nvptx64", "amdgpu",
];

/// The platforms `table` names, in order; empty when it names none. A value that is not a list of strings gives the
/// `as_strings` error; each entry that is not `<os>-<arch>`, as a receipt names its platform, is an error at that
/// entry, and the good entries are kept.
pub(crate) fn read_platforms(table: &DeTable<'_>, errors: &mut Vec<ValueError>) -> Vec<String> {
    let Some(value) = table.get("platforms") else {
        return Vec::new();
    };
    let names = match as_strings(value, "platforms") {
        Ok(names) => names,
        Err(e) => {
            errors.push(e);
            return Vec::new();
        }
    };
    // as_strings succeeded, so the value is a list and each name is the item at the same place.
    let items = value.get_ref().as_array().into_iter().flatten();
    let mut kept = Vec::new();
    for (name, item) in names.into_iter().zip(items) {
        match unknown_fix(&name) {
            None => kept.push(name),
            Some(fix) => {
                errors.push(ValueError { at: item.span().start, what: format!("unknown platform `{name}`"), fix })
            }
        }
    }
    kept
}

/// `None` for a platform name receipts can write; else the fix for it. The os ends at the first `-`.
fn unknown_fix(name: &str) -> Option<String> {
    let (os, arch) = name.split_once('-').unwrap_or((name, ""));
    match (OSES.contains(&os), arch) {
        (true, arch) if ARCHES.contains(&arch) => None,
        // Rust calls it aarch64; a receipt writes arm64.
        (true, "aarch64") => Some(format!("write {os}-arm64")),
        _ => Some("write <os>-<arch>, such as macos-arm64 or linux-x86_64".to_string()),
    }
}

#[cfg(test)]
#[path = "read_platforms_tests.rs"]
mod read_platforms_tests;
