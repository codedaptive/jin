use std::ffi::OsString;
use std::path::{Component, Path, PathBuf};

pub(super) fn rustc_argv(
    args: Vec<OsString>,
    cwd: &Path,
    top: &Path,
    caller: OsString,
    canonical: impl Fn(&Path) -> Option<PathBuf>,
) -> Vec<OsString> {
    let mut command: Vec<_> = args.into_iter().skip(1).collect();
    if caller.is_empty() {
        return command;
    }
    let Some(source) = root_source(&command) else { return command };
    let resolve = |path: &Path| canonical(path).unwrap_or_else(|| normalized(path));
    if !resolve(&cwd.join(source)).starts_with(resolve(top)) {
        command.insert(0, caller);
    }
    command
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

fn normalized(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for part in path.components() {
        if part == Component::ParentDir {
            result.pop();
        } else {
            result.push(part);
        }
    }
    result
}
