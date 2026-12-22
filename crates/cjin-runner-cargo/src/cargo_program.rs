use std::ffi::OsString;
use std::path::Path;

use super::toolchain_env::toolchain_env;

pub(super) fn cargo_program(
    windows: bool,
    cargo: Option<OsString>,
    var: impl Fn(&str) -> Option<String>,
    exists: impl Fn(&Path) -> bool,
) -> OsString {
    if let Some(cargo) = cargo {
        return cargo;
    }
    let [(_, cargo_home), _] = toolchain_env(windows, &var);
    let (separator, suffix) = if windows { ("\\", ".exe") } else { ("/", "") };
    let candidate = format!("{cargo_home}{separator}bin{separator}cargo{suffix}");
    if exists(Path::new(&candidate)) {
        candidate.into()
    } else {
        "cargo".into()
    }
}
