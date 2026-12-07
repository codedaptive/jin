use crate::find_package::find_package;
use crate::test_file::file;
use crate::test_reader::TestReader;
use crate::{Check, Cover, Kind};

/// A cargo check declared in `file`, covering `package`, running `run`.
pub(crate) fn package_check(package: Option<&str>, file: &str, run: &[&str]) -> Check {
    Check {
        runner: Some("cargo".into()),
        ..Check::new(
            "example".into(),
            file.into(),
            run.iter().map(|word| (*word).to_owned()).collect(),
            Kind::Test,
            Cover::Package(package.map(str::to_owned)),
        )
    }
}

/// A run that names no package.
pub(crate) const PLAIN: &[&str] = &["true"];

/// A case's name, the cover's `package`, the check's file, the run's words, whether the unreadable
/// `crates/broken/Cargo.toml` is there too, the paths the reader refuses, and the expected folder or error with whether it is a read failure.
pub(crate) type Row = (&'static str, Option<&'static str>, &'static str, &'static [&'static str], bool, &'static [&'static str], Result<&'static str, (String, bool)>);

/// A check file at `tools/`, above no package.
#[allow(non_upper_case_globals)] // lower case so the rows moved out of one table keep their text
pub(crate) const tools: &str = "tools/jin.toml";

/// Runs each row against the manifests above (with the unreadable one where the row asks) and fails naming every
/// row that does not give what it expects.
pub(crate) fn assert_rows(rows: impl IntoIterator<Item = Row>) {
    let readable = [
        file("Cargo.toml", b"[workspace]\nmembers = [\"crates/*\"]\n"),
        file("crates/app/Cargo.toml", b"[package]\nname = \"app\"\n"),
        file("crates/app/tests/jin.toml", b""),
        file("crates/core/Cargo.toml", b"[package]\nname = \"core\"\n"),
        file("new/core/Cargo.toml", b"[package]\nname = \"twin\"\n"),
        file("old/core/Cargo.toml", b"[package]\nname = \"twin\"\n"),
        file("tools/jin.toml", b""),
        file("tools/odd/Cargo.toml", b"[dependencies]\n"),
    ];
    let broken = file("crates/broken/Cargo.toml", &[0xff, 0xfe]);
    let mut failures = Vec::new();
    for (name, package, check_file, run, with_broken, refused, expected) in rows {
        let mut entries = readable.to_vec();
        if with_broken {
            entries.insert(3, broken.clone());
        }
        let reader = TestReader { entries, refused: refused.to_vec() };
        let got = find_package(&reader, &package_check(package, check_file, run)).map_err(|e| (e.to_string(), e.is_read_failure()));
        if got != expected.map(str::to_owned) {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
