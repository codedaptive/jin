use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(super) fn rustc_argv(
    args: Vec<OsString>,
    cwd: &Path,
    top: &Path,
    caller: OsString,
    canonical: impl Fn(&Path) -> Result<PathBuf, String>,
) -> Result<Vec<OsString>, String> {
    let mut command: Vec<_> = args.into_iter().skip(1).collect();
    if caller.is_empty() {
        return Ok(command);
    }
    let Some(source) = root_source(&command) else { return Ok(command) };
    if !canonical(&cwd.join(source))?.starts_with(canonical(top)?) {
        command.insert(0, caller);
    }
    Ok(command)
}

fn root_source(command: &[OsString]) -> Option<&Path> {
    let mut args = command.iter().skip(1);
    while let Some(arg) = args.next() {
        match arg.to_str() {
            Some("--crate-name" | "--crate-type" | "--edition" | "--emit" | "--out-dir" | "--extern"
                | "--cfg" | "--check-cfg" | "--target" | "--sysroot" | "--print" | "--remap-path-prefix"
                | "-C" | "-L" | "-l" | "-o" | "-Z") => { args.next(); }
            _ if arg.as_encoded_bytes().starts_with(b"-") => continue,
            _ if Path::new(arg).extension().is_some_and(|ext| ext == "rs") => return Some(Path::new(arg)),
            _ => continue,
        }
    }
    None
}
