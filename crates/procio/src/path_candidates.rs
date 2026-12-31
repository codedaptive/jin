//! `path_candidates`: the files a program name could be, in the order they are tried. Pure: reads no file and no
//! variable; PATH and PATHEXT are given.

use std::env;
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

/// Every path `program` could name, in lookup order; an empty program has none.
///
/// A program holding a path separator is a path: the candidates are its expanded names, unjoined, and PATH is not
/// read; `find_program` (behind `resolve_program` and `which_for`) places it under `cmd.cwd`; `which` checks a
/// relative one against this process's folder. Otherwise each PATH entry, in order, joined with each expanded
/// name. Empty entries are skipped (POSIX reads them as the current directory, so this lookup does not add it); an
/// explicit entry such as `.` is kept as written.
///
/// Expansion: with no PATHEXT, the name as given. With one, its `;`-separated extensions (empty entries skipped): a
/// name whose extension is among them (ignoring ASCII case) is tried as given; any other name is tried with each
/// extension appended, in order, and never bare. That is cmd.exe's rule, and it matters: Node installs an
/// extensionless `npm` shell script, which Windows cannot start, beside `npm.cmd`.
pub(crate) fn path_candidates(program: &OsStr, path_var: Option<&OsStr>, pathext: Option<&OsStr>) -> Vec<PathBuf> {
    if program.is_empty() {
        return Vec::new();
    }
    let names = expanded(program, pathext);
    if program.as_encoded_bytes().iter().any(|&b| std::path::is_separator(char::from(b))) {
        return names.into_iter().map(PathBuf::from).collect();
    }
    let Some(path_var) = path_var else { return Vec::new() };
    env::split_paths(path_var)
        .filter(|dir| !dir.as_os_str().is_empty())
        .flat_map(|dir| names.iter().map(move |name| dir.join(name)))
        .collect()
}

/// The names `program` is tried as, under `pathext` (see `path_candidates`).
fn expanded(program: &OsStr, pathext: Option<&OsStr>) -> Vec<OsString> {
    let Some(pathext) = pathext else { return vec![program.to_owned()] };
    let pathext = pathext.to_string_lossy();
    let extensions: Vec<&str> = pathext.split(';').filter(|ext| !ext.is_empty()).collect();
    let known = Path::new(program).extension().is_some_and(|ext| {
        extensions.iter().any(|known| known.strip_prefix('.').is_some_and(|known| ext.eq_ignore_ascii_case(known)))
    });
    if known {
        return vec![program.to_owned()];
    }
    extensions
        .iter()
        .map(|ext| {
            let mut name = program.to_owned();
            name.push(ext);
            name
        })
        .collect()
}
