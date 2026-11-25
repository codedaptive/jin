use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use super::program_in_folder::program_in_folder;

#[test]
fn program_in_folder_joins_only_a_relative_program_holding_a_separator() {
    // Compared as paths: the join's separator is the platform's (`\` on Windows), and both mean the same file.
    let rows = [
        ("relative with separator joined", "./scripts/lint.sh", "/repo/sub/./scripts/lint.sh"),
        ("relative nested path joined", "bin/rustc", "/repo/sub/bin/rustc"),
        ("bare name kept", "make", "make"),
        ("absolute kept", "/usr/bin/make", "/usr/bin/make"),
    ];
    for (name, program, expected) in rows {
        let found = program_in_folder(OsStr::new(program), Path::new("/repo/sub"));
        assert_eq!(PathBuf::from(found), PathBuf::from(expected), "{name}");
    }
}
