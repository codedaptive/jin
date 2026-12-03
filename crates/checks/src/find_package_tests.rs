use crate::find_package::find_package;
use crate::test_file::file;
use crate::test_reader::TestReader;
use crate::{Check, Cover, Kind};

/// A cargo check declared in `file`, covering `package`, running `run`.
fn package_check(package: Option<&str>, file: &str, run: &[&str]) -> Check {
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
const PLAIN: &[&str] = &["true"];

/// A case's name, the cover's `package`, the check's file, the run's words, whether the unreadable
/// `crates/broken/Cargo.toml` is there too, the paths the reader refuses, and the expected folder or error with whether it is a read failure.
type Row = (&'static str, Option<&'static str>, &'static str, &'static [&'static str], bool, &'static [&'static str], Result<&'static str, (String, bool)>);

#[test]
fn find_package_finds_the_named_or_nearest_package_or_names_the_fix() {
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
    let fix = "name the paths in covers, or add them with also";
    let read_fix = "check that git can read the repository, then run again";
    let app_test = "crates/app/tests/jin.toml";
    let tools = "tools/jin.toml";
    let top = "jin.toml";
    let run_fix = "name the package with `package`, or fix the command";
    let rows: [Row; 20] = [
        ("named core, from anywhere", Some("core"), tools, PLAIN, false, &[], Ok("crates/core")),
        ("nearest, from a subfolder of the package", None, app_test, PLAIN, false, &[], Ok("crates/app")),
        (
            "named, in no manifest",
            Some("gone"),
            tools,
            PLAIN,
            false,
            &[],
            Err((format!("no Cargo.toml git sees has a package named `gone`: {fix}"), false)),
        ),
        (
            "named, in two folders",
            Some("twin"),
            tools,
            PLAIN,
            false,
            &[],
            Err((format!("the package `twin` is in both new/core/Cargo.toml and old/core/Cargo.toml: {fix}"), false)),
        ),
        (
            "named, in two folders, and a manifest unreadable",
            Some("twin"),
            tools,
            PLAIN,
            true,
            &[],
            Err((
                format!(
                    "the package `twin` is in both new/core/Cargo.toml and old/core/Cargo.toml, and \
                     crates/broken/Cargo.toml is not UTF-8, so the package cover cannot read it: fix them, or {fix}"
                ),
                false,
            )),
        ),
        (
            "nearest, only a workspace above",
            None,
            tools,
            PLAIN,
            false,
            &[],
            Err((
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p \
                 or --manifest-path, or use a path cover"
                    .into(),
                false,
            )),
        ),
        ("named, an unrelated unreadable manifest skipped", Some("app"), tools, PLAIN, true, &[], Ok("crates/app")),
        (
            "named, its own manifest unreadable",
            Some("broken"),
            tools,
            PLAIN,
            true,
            &[],
            Err((
                format!(
                    "no readable Cargo.toml names the package `broken`, and crates/broken/Cargo.toml is not UTF-8, so \
                     the package cover cannot read it: fix them, or {fix}"
                ),
                false,
            )),
        ),
        (
            "named, a manifest git could not read",
            Some("app"),
            tools,
            PLAIN,
            false,
            &["crates/core/Cargo.toml"],
            Err((format!("crates/core/Cargo.toml could not be read (refused): {read_fix}"), true)),
        ),
        ("-p, from a virtual-workspace top", None, top, &["cargo", "test", "-p", "app"], false, &[], Ok("crates/app")),
        ("--package", None, tools, &["cargo", "test", "--package", "core"], false, &[], Ok("crates/core")),
        (
            "--manifest-path, from a virtual-workspace top",
            None,
            top,
            &["cargo", "test", "--manifest-path", "crates/core/Cargo.toml"],
            false,
            &[],
            Ok("crates/core"),
        ),
        (
            "both, the manifest's package is the one named",
            None,
            top,
            &["cargo", "test", "-p", "app", "--manifest-path", "crates/app/Cargo.toml"],
            false,
            &[],
            Ok("crates/app"),
        ),
        (
            "both, a name in two folders and the manifest of one",
            None,
            top,
            &["cargo", "test", "-p", "twin", "--manifest-path", "new/core/Cargo.toml"],
            false,
            &[],
            Ok("new/core"),
        ),
        (
            "both, the manifest's package is another",
            None,
            top,
            &["cargo", "test", "-p", "core", "--manifest-path", "crates/app/Cargo.toml"],
            false,
            &[],
            Ok("crates/core"),
        ),
        (
            "--manifest-path outside the repository",
            None,
            tools,
            &["cargo", "test", "--manifest-path", "../../x/Cargo.toml"],
            false,
            &[],
            Err((
                format!("check `example`: --manifest-path ../../x/Cargo.toml: the path leaves the repository: {run_fix}"),
                false,
            )),
        ),
        (
            "--manifest-path to the virtual top",
            None,
            top,
            &["cargo", "test", "--manifest-path", "Cargo.toml"],
            false,
            &[],
            Err((
                "check `example`: Cargo.toml has no [package], so the run names no one package: name it with -p or \
                 `package`"
                    .into(),
                false,
            )),
        ),
        (
            "--manifest-path to a manifest with neither [package] nor [workspace]",
            None,
            top,
            &["cargo", "test", "--manifest-path", "tools/odd/Cargo.toml"],
            false,
            &[],
            Err((
                "check `example`: tools/odd/Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix \
                 the manifest, or name the package with -p or `package`"
                    .into(),
                false,
            )),
        ),
        (
            "--manifest-path that git does not track",
            None,
            top,
            &["cargo", "test", "--manifest-path", "crates/gone/Cargo.toml"],
            false,
            &[],
            Err((
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest"
                    .into(),
                false,
            )),
        ),
        ("the package field wins over -p", Some("core"), tools, &["cargo", "test", "-p", "app"], false, &[], Ok("crates/core")),
    ];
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
