use crate::built_packages::built_packages;
use crate::test_file::file;
use crate::test_reader::TestReader;
use crate::{Check, Cover, Kind};

#[test]
fn built_packages_reads_what_the_run_builds() {
    let reader = TestReader {
        entries: vec![
            file("Cargo.toml", b"[workspace]\nmembers = [\"crates/*\"]\n"),
            file("crates/app/Cargo.toml", b"[package]\nname = \"app\"\n"),
            file("crates/beta/Cargo.toml", b"[package]\nname = \"beta\"\n"),
            file("crates/zed/Cargo.toml", b"[package]\nname = \"zed\"\n[dependencies]\nutil = { path = \"../../lib/util\" }\n"),
            file("lib/util/Cargo.toml", b"[package]\nname = \"util\"\n"),
            file("tools/gen/Cargo.toml", b"[package]\nname = \"gen\"\n"),
            file("tools/app/Cargo.toml", b"[package]\nname = \"app\"\n"),
        ],
        refused: vec![],
    };
    let members: Vec<String> = ["crates/app", "crates/beta", "crates/zed"].map(str::to_owned).to_vec();
    // Each row's name, the run's words, and what it gives: the folders, or an error's message and whether it carries
    // the no-package mark (false in every row here). The members are the folders cargo can select.
    let rows: [(&str, &[&str], &str); 17] = [
        ("--workspace", &["cargo", "test", "--workspace"], r#"["crates/app", "crates/beta", "crates/zed"]"#),
        ("--all", &["cargo", "test", "--all", "--lib"], r#"["crates/app", "crates/beta", "crates/zed"]"#),
        ("--workspace --exclude beta", &["cargo", "test", "--workspace", "--exclude", "beta"], r#"["crates/app", "crates/zed"]"#),
        (
            "--exclude= repeated, one a glob",
            &["cargo", "test", "--all", "--exclude=z?d", "--exclude", "a*"],
            r#"["crates/beta"]"#,
        ),
        (
            "--exclude without --workspace: cargo refuses it",
            &["cargo", "test", "--exclude", "app"],
            "check `example`: --exclude can only be used together with --workspace: fix the command, false",
        ),
        (
            "--workspace with a --manifest-path git does not track",
            &["cargo", "test", "--workspace", "--manifest-path", "../../gone/Cargo.toml"],
            "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest, false",
        ),
        (
            "two names with a --manifest-path outside the repository",
            &["cargo", "test", "-p", "app", "-p", "beta", "--manifest-path", "../../../../elsewhere/Cargo.toml"],
            "check `example`: --manifest-path ../../../../elsewhere/Cargo.toml: the path leaves the repository: fix the command, false",
        ),
        (
            "--exclude with no value",
            &["cargo", "test", "--workspace", "--exclude"],
            "check `example`: --exclude has no value: fix the command, false",
        ),
        (
            "--exclude= empty",
            &["cargo", "test", "--workspace", "--exclude="],
            "check `example`: --exclude has no value: fix the command, false",
        ),
        ("--workspace after -- is the tests'", &["cargo", "test", "--", "--workspace"], r#"["crates/app"]"#),
        ("two names, in name order", &["cargo", "test", "-p", "zed", "--package=beta"], r#"["crates/beta", "crates/zed"]"#),
        ("the same name twice is one", &["cargo", "test", "-p", "beta", "-p", "beta"], r#"["crates/beta"]"#),
        ("-p with no value", &["cargo", "test", "-p"], "check `example`: -p has no value: fix the command, false"),
        (
            "two names, one in no folder",
            &["cargo", "test", "-p", "beta", "-p", "gone"],
            "no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also, false",
        ),
        ("-p of a member's path dependency", &["cargo", "test", "-p", "util"], r#"["lib/util"]"#),
        (
            "-p of a package cargo cannot select",
            &["cargo", "test", "-p", "gen"],
            "check `example`: -p gen names tools/gen/Cargo.toml, which cargo cannot select: it is not the loaded package, \
             a member of its workspace or a path dependency of one: fix the command, false",
        ),
        (
            "two names, one cargo cannot select",
            &["cargo", "test", "-p", "beta", "-p", "gen"],
            "check `example`: -p gen names tools/gen/Cargo.toml, which cargo cannot select: it is not the loaded package, \
             a member of its workspace or a path dependency of one: fix the command, false",
        ),
    ];
    let mut failures = Vec::new();
    for (name, run, expected) in rows {
        let run = run.iter().map(|word| (*word).to_owned()).collect();
        let check = Check::new("example".into(), "crates/app/tests/jin.toml".into(), run, Kind::Test, Cover::Package(None));
        let got = match built_packages(&reader, &check, &members, &members) {
            Ok(folders) => format!("{folders:?}"),
            Err(e) => format!("{}, {}", e, e.is_no_package()),
        };
        if got != expected {
            failures.push(format!("{name}: got {got}"));
        }
    }
    let covered_rows: [(&str, &str, &[&str], &str); 2] = [
        (
            "cover beta, -p gen cannot be selected",
            "beta",
            &["cargo", "test", "-p", "gen"],
            "check `example`: -p gen names tools/gen/Cargo.toml, which cargo cannot select: it is not the loaded package, \
             a member of its workspace or a path dependency of one: fix the command, false",
        ),
        (
            "cover zed, -p app selects the named manifest",
            "zed",
            &["cargo", "test", "-p", "app", "--manifest-path", "../Cargo.toml"],
            r#"["crates/app"]"#,
        ),
    ];
    for (name, cover, run, expected) in covered_rows {
        let run = run.iter().map(|word| (*word).to_owned()).collect();
        let check = Check::new(
            "example".into(), "crates/app/tests/jin.toml".into(), run, Kind::Test, Cover::Package(Some(cover.into())),
        );
        let got = match built_packages(&reader, &check, &members, &members) {
            Ok(folders) => format!("{folders:?}"),
            Err(e) => format!("{}, {}", e, e.is_no_package()),
        };
        if got != expected {
            failures.push(format!("{name}: got {got}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
