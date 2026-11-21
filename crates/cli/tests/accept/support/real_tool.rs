use std::env;
use std::ffi::OsStr;
use std::fs::{self, File};
use std::io::Read;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};

/// How much of a program `real_tool` reads to tell a slot shim: a shim is a two-line script, far shorter than this.
const SHIM_HEAD: u64 = 512;

/// The first program named `name` in the folders of `path` (a PATH value) that is an executable file and not a
/// codeteam slot shim, or None. A slot shim (`exec .../codeteam-slot <tool> "$@"`) hands the call to codeteam's build
/// slots, which need codeteam's variables; the acceptance cases set none, so they run the real program behind it.
pub fn real_tool(name: &str, path: &OsStr) -> Option<PathBuf> {
    env::split_paths(path).map(|dir| dir.join(name)).find(|file| is_program(file) && !is_slot_shim(file))
}

fn is_program(file: &Path) -> bool {
    fs::metadata(file).is_ok_and(|meta| meta.is_file() && meta.permissions().mode() & 0o111 != 0)
}

/// True when the first SHIM_HEAD bytes of `file` name codeteam-slot.
fn is_slot_shim(file: &Path) -> bool {
    let mut head = Vec::new();
    let read = File::open(file).and_then(|f| f.take(SHIM_HEAD).read_to_end(&mut head));
    read.is_ok() && head.windows(b"codeteam-slot".len()).any(|w| w == b"codeteam-slot")
}
