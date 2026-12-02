use crate::test_reader::TestReader;
use crate::{outside_members, Check, Cover, EntryKind, Kind};

type Entry = (String, EntryKind, Vec<u8>);

fn file(path: &str, text: &str) -> Entry {
    (path.into(), EntryKind::File, text.as_bytes().to_vec())
}

/// Members under `crates/`, with the top Cargo.toml `top`: app depends on mid by path; beta and leaf on nothing.
fn workspace(top: &str) -> Vec<Entry> {
    vec![
        file("Cargo.toml", top),
        file("crates/app/Cargo.toml", "[package]\nname = \"app\"\n[dependencies]\nmid = { path = \"../mid\" }\n"),
        file("crates/app/tests/jin.toml", ""),
        file("crates/beta/Cargo.toml", "[package]\nname = \"beta\"\n"),
        file("crates/leaf/Cargo.toml", "[package]\nname = \"leaf\"\n"),
        file("crates/mid/Cargo.toml", "[package]\nname = \"mid\"\n"),
    ]
}

/// A check with the runner, cover and file given, run `true`, kind test.
fn check(runner: &str, cover: Cover, file: &str) -> Check {
    Check { runner: Some(runner.into()), ..Check::new("example".into(), file.into(), vec!["true".into()], Kind::Test, cover) }
}

/// What `outside_members` gives: the manifests, or an error as its message's start and end (the whole message when
/// the end is empty) and whether it is a read failure.
#[derive(Debug)]
enum Want {
    Manifests(Vec<&'static str>),
    Error(&'static str, &'static str, bool),
}

/// A case's name, the entries, the path the reader refuses to read, the check, and what it gives.
type Row = (&'static str, Vec<Entry>, &'static str, Check, Want);

#[test]
fn outside_members_lists_the_members_the_package_does_not_depend_on() {
    let members = "[workspace]\nmembers = [\"crates/*\"]\n";
    let top_package =
        "[package]\nname = \"top\"\n[dependencies]\nmid = { path = \"crates/mid\" }\n[workspace]\nmembers = [\".\", \"crates/*\"]\n";
    let app = "crates/app/tests/jin.toml";
    let package = || Cover::Package(None);
    let rows: Vec<Row> = vec![
        (
            "members outside the package and its path dependency, sorted",
            workspace(members),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "a path cover works as a package cover",
            workspace(members),
            "",
            check("cargo", Cover::Paths(vec!["crates/app".into()]), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "top package: a member's check never lists the top Cargo.toml",
            workspace(top_package),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "top package: its own check lists the members it does not depend on",
            workspace(top_package),
            "",
            check("cargo", package(), "tests/jin.toml"),
            Want::Manifests(vec!["crates/app/Cargo.toml", "crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "no workspace in the top",
            vec![file("Cargo.toml", "[package]\nname = \"solo\"\n")],
            "",
            check("cargo", package(), "tests/jin.toml"),
            Want::Manifests(vec![]),
        ),
        (
            "no top Cargo.toml",
            vec![file("crates/app/Cargo.toml", "[package]\nname = \"app\"\n")],
            "",
            check("cargo", package(), app),
            Want::Manifests(vec![]),
        ),
        ("runner not cargo", workspace(members), "", check("pytest", package(), app), Want::Manifests(vec![])),
        (
            "no package above the check file",
            workspace(members),
            "",
            check("cargo", package(), "tools/jin.toml"),
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "a member outside the repository",
            workspace("[workspace]\nmembers = [\"../far\"]\n"),
            "",
            check("cargo", package(), app),
            Want::Error(
                "the workspace member `../far` is outside the repository: fix the members list, or write jin.toml by hand",
                "",
                false,
            ),
        ),
        (
            "top Cargo.toml not TOML",
            workspace("[workspace\n"),
            "",
            check("cargo", package(), app),
            Want::Error(
                "Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "top Cargo.toml refused",
            workspace(members),
            "Cargo.toml",
            check("cargo", package(), app),
            Want::Error(
                "Cargo.toml could not be read (refused): check that git can read the repository, then run again",
                "",
                true,
            ),
        ),
    ];
    let mut failures = Vec::new();
    for (name, entries, refused, check, want) in rows {
        let got = outside_members(&check, &TestReader { entries, refused: vec![refused] });
        let ok = match (&got, &want) {
            (Ok(found), Want::Manifests(expected)) => found == expected,
            (Err(e), Want::Error(whole, "", read_failure)) => e.to_string() == *whole && e.is_read_failure() == *read_failure,
            (Err(e), Want::Error(start, end, read_failure)) => {
                let message = e.to_string();
                message.starts_with(start) && message.ends_with(end) && e.is_read_failure() == *read_failure
            }
            _ => false,
        };
        if !ok {
            failures.push(format!("{name}: want {want:?}, got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
