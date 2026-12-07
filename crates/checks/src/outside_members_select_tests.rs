use crate::outside_members;
use crate::test_file::file;
use crate::test_reader::TestReader;
use crate::{Check, Cover, Kind};

/// `-p` names cargo can and cannot select (spec s8): the loaded package, a member of its workspace, or a path
/// dependency of one of those.
#[test]
fn outside_members_refuses_a_package_cargo_cannot_select() {
    // No workspace: `app` is loaded, depends on `util` by path; `other` is alone in its folder.
    let plain = TestReader {
        entries: vec![
            file("app/Cargo.toml", b"[package]\nname = \"app\"\n[dependencies]\nutil = { path = \"../util\" }\n"),
            file("util/Cargo.toml", b"[package]\nname = \"util\"\n"),
            file("other/Cargo.toml", b"[package]\nname = \"other\"\n"),
        ],
        refused: vec![],
    };
    // A workspace of one member, `crates/a`; `other` is neither a member nor a path dependency of one.
    let workspace = TestReader {
        entries: vec![
            file("Cargo.toml", b"[workspace]\nmembers = [\"crates/a\"]\n"),
            file("crates/a/Cargo.toml", b"[package]\nname = \"a\"\n"),
            file("other/Cargo.toml", b"[package]\nname = \"other\"\n"),
        ],
        refused: vec![],
    };
    // Each row's name, its repository, the check file, the `-p` name, and what `outside_members` gives.
    let rows: [(&str, &TestReader, &str, &str, &str); 5] = [
        (
            "outside the loaded package's path closure",
            &plain,
            "app/jin.toml",
            "other",
            "check `example`: -p other names other/Cargo.toml, which cargo cannot select: it is not the loaded package, \
             a member of its workspace or a path dependency of one: fix the command",
        ),
        ("a path dependency of the loaded package", &plain, "app/jin.toml", "util", "[]"),
        ("the loaded package itself", &plain, "app/jin.toml", "app", "[]"),
        (
            "a registry name, in no folder",
            &plain,
            "app/jin.toml",
            "serde",
            "no Cargo.toml git sees has a package named `serde`: name the paths in covers, or add them with also",
        ),
        (
            "with a workspace, outside its members' path closure",
            &workspace,
            "crates/a/jin.toml",
            "other",
            "check `example`: -p other names other/Cargo.toml, which cargo cannot select: it is not the loaded package, \
             a member of its workspace or a path dependency of one: fix the command",
        ),
    ];
    let mut failures = Vec::new();
    for (name, reader, file, package, expected) in rows {
        let run = ["cargo", "test", "-p", package].map(str::to_owned).to_vec();
        let check = Check {
            runner: Some("cargo".into()),
            ..Check::new("example".into(), file.into(), run, Kind::Test, Cover::Package(None))
        };
        let got = match outside_members(&check, reader) {
            Ok(manifests) => format!("{manifests:?}"),
            Err(e) => e.to_string(),
        };
        if got != expected {
            failures.push(format!("{name}: got {got}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
