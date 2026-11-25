use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use super::install_host_real::host_from;
use super::InstallHost;
use crate::args::UsageError;

fn exe() -> io::Result<PathBuf> {
    Ok(PathBuf::from("/opt/tools/tensile"))
}

fn gone() -> io::Result<PathBuf> {
    Err(io::Error::new(io::ErrorKind::NotFound, "gone"))
}

// An absolute HOME in the platform's form: on Windows a path needs a drive to be absolute.
#[cfg(windows)]
const HOME: &str = "C:/home/ann";
#[cfg(not(windows))]
const HOME: &str = "/home/ann";

fn os(text: &str) -> Option<OsString> {
    Some(OsString::from(text))
}

#[test]
fn every_value_lands_in_its_field() {
    let host = host_from(os(HOME), os("/usr/bin:/bin"), exe(), Path::new("/work/project"), true);
    assert_eq!(
        host,
        Ok(InstallHost {
            home: PathBuf::from(HOME),
            path_var: os("/usr/bin:/bin"),
            exe: PathBuf::from("/opt/tools/tensile"),
            cwd: PathBuf::from("/work/project"),
            prefixes: vec![PathBuf::from("/opt/homebrew"), PathBuf::from("/usr/local")],
            interactive: true,
        })
    );
    let unset = host_from(os(HOME), None, exe(), Path::new("/w"), false).map(|h| h.path_var);
    assert_eq!(unset, Ok(None));
    let empty = host_from(os(HOME), os(""), exe(), Path::new("/w"), false).map(|h| h.path_var);
    assert_eq!(empty, Ok(os("")));
}

#[test]
fn each_cause_has_its_what_and_fix_home_first() {
    let unset = UsageError {
        what: "HOME is not set".to_string(),
        fix: "set HOME to your home folder, then run the command again".to_string(),
    };
    let relative = UsageError {
        what: "HOME is not an absolute path: home/ann".to_string(),
        fix: "set HOME to the absolute path of your home folder, then run the command again".to_string(),
    };
    let missing = UsageError {
        what: "cannot find the running binary: gone".to_string(),
        fix: "run tensile from its file (not through a deleted or moved path), then try again".to_string(),
    };
    let rows = [
        (None, exe(), &unset),
        (os(""), exe(), &unset),
        (None, gone(), &unset),
        (os("home/ann"), exe(), &relative),
        (os("home/ann"), gone(), &relative),
        (os(HOME), gone(), &missing),
    ];
    for (home, exe, want) in rows {
        let label = format!("{home:?} {exe:?}");
        assert_eq!(host_from(home, None, exe, Path::new("/w"), false), Err(want.clone()), "{label}");
    }
}
