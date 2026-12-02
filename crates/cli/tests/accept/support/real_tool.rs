use std::env;
use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

/// How much of a program `real_tool` reads to tell a slot shim: a shim is a two-line script, far shorter than this.
const SHIM_HEAD: u64 = 512;

/// The first program named `name` in the folders of `path` (a PATH value) that is a program file and not a codeteam
/// slot shim, or None. A slot shim (`exec .../codeteam-slot <tool> "$@"`) hands the call to codeteam's build slots,
/// which need codeteam's variables; the acceptance cases set none, so they run the real program behind it.
///
/// On unix a program file has an exec bit and is named `name`. On Windows, which has no exec bit, it is any file named
/// `name` with one of PATHEXT's extensions (Windows' default list when PATHEXT is not set), tried in PATHEXT's order
/// within each folder, as Windows finds a program.
pub fn real_tool(name: &str, path: &OsStr) -> Option<PathBuf> {
    let names = names(name);
    env::split_paths(path)
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .find(|file| is_program(file) && !is_slot_shim(file))
}

#[cfg(not(windows))]
fn names(name: &str) -> Vec<OsString> {
    vec![name.into()]
}

#[cfg(windows)]
fn names(name: &str) -> Vec<OsString> {
    let pathext = env::var("PATHEXT").unwrap_or_else(|_| ".COM;.EXE;.BAT;.CMD".to_string());
    pathext.split(';').filter(|ext| !ext.is_empty()).map(|ext| format!("{name}{ext}").into()).collect()
}

#[cfg(not(windows))]
fn is_program(file: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    fs::metadata(file).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

#[cfg(windows)]
fn is_program(file: &Path) -> bool {
    fs::metadata(file).is_ok_and(|meta| meta.is_file())
}

/// True when the first SHIM_HEAD bytes of `file` name codeteam-slot.
fn is_slot_shim(file: &Path) -> bool {
    let mut head = Vec::new();
    let read = File::open(file).and_then(|f| f.take(SHIM_HEAD).read_to_end(&mut head));
    read.is_ok() && head.windows(b"codeteam-slot".len()).any(|w| w == b"codeteam-slot")
}
