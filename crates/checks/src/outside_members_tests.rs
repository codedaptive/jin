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

/// Members `crates/*`: app, holding the check file, depends by path on each of `app_deps`, beta on each of `beta_deps`
/// (paths from the top, the `i`th named `d{i}`), and `more` are the other manifests, by folder and text.
fn outside_reads(app_deps: &[&str], beta_deps: &[&str], more: &[(&str, &str)]) -> Vec<Entry> {
    let manifest = |name: &str, deps: &[&str]| {
        let deps: String =
            deps.iter().enumerate().map(|(i, dep)| format!("d{i} = {{ path = \"../../{dep}\" }}\n")).collect();
        format!("[package]\nname = \"{name}\"\n[dependencies]\n{deps}")
    };
    let mut entries = vec![
        file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        file("crates/app/Cargo.toml", &manifest("app", app_deps)),
        file("crates/app/tests/jin.toml", ""),
        file("crates/beta/Cargo.toml", &manifest("beta", beta_deps)),
    ];
    entries.extend(more.iter().map(|(folder, text)| file(&format!("{folder}/Cargo.toml"), text)));
    entries
}

/// A check with the runner, cover and file given, run `true`, kind test.
fn check(runner: &str, cover: Cover, file: &str) -> Check {
    Check { runner: Some(runner.into()), ..Check::new("example".into(), file.into(), vec!["true".into()], Kind::Test, cover) }
}

/// `entries` with the file at `path` holding `text`, in place of the one there or added.
fn with(entries: Vec<Entry>, path: &str, text: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = entries.into_iter().filter(|(at, _, _)| at != path).collect();
    entries.push(file(path, text));
    entries
}

/// `workspace(top)` with a nested workspace at `tools/ws` whose members are `a`, `./b/` and `c`, a depending on b.
fn nested(top: &str) -> Vec<Entry> {
    let mut entries = workspace(top);
    entries.extend([
        file("tools/ws/Cargo.toml", "[workspace]\nmembers = [\"a\", \"./b/\", \"c\"]\n"),
        file("tools/ws/a/Cargo.toml", "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\n"),
        file("tools/ws/b/Cargo.toml", "[package]\nname = \"b\"\n"),
        file("tools/ws/c/Cargo.toml", "[package]\nname = \"c\"\n"),
    ]);
    entries
}

/// A cargo check in `file`, cover `package`, running `run`.
fn run(file: &str, run: &[&str]) -> Check {
    Check { run: run.iter().map(|word| (*word).to_owned()).collect(), ..check("cargo", Cover::Package(None), file) }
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
    let plain = |name: &str| format!("[package]\nname = \"{name}\"\n");
    let to_b = "[package]\nname = \"a\"\n[dependencies]\nb = { path = \"../b\" }\n";
    let to_a = "[package]\nname = \"b\"\n[dependencies]\na = { path = \"../a\" }\n";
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
        ("no package above the check file", workspace(members), "", check("cargo", package(), "tools/jin.toml"), Want::Manifests(vec![])),
        ("virtual top: cargo test --workspace at the top", workspace(members), "", run("jin.toml", &["cargo", "test", "--workspace"]), Want::Manifests(vec![])),
        ("--workspace from a member's check", workspace(members), "", run(app, &["cargo", "test", "--workspace"]), Want::Manifests(vec![])),
        ("--all from a member's check", workspace(members), "", run(app, &["cargo", "test", "--all"]), Want::Manifests(vec![])),
        (
            "-p app -p beta: what either takes is not listed",
            workspace(members),
            "",
            run(app, &["cargo", "test", "-p", "app", "-p", "beta"]),
            Want::Manifests(vec!["crates/leaf/Cargo.toml"]),
        ),
        (
            "a name in two folders",
            with(workspace(members), "crates/dup/Cargo.toml", &plain("app")),
            "",
            run(app, &["cargo", "test", "-p", "app"]),
            Want::Error(
                "the package `app` is in both crates/app/Cargo.toml and crates/dup/Cargo.toml: name the paths in covers, or add \
                 them with also",
                "",
                false,
            ),
        ),
        (
            "-p naming no package",
            workspace(members),
            "",
            run(app, &["cargo", "test", "-p", "gone"]),
            Want::Error("no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also", "", false),
        ),
        (
            "-p with no value",
            workspace(members),
            "",
            run(app, &["cargo", "test", "-p"]),
            Want::Error("check `example`: -p has no value: fix the command", "", false),
        ),
        (
            "--exclude without --workspace",
            workspace(members),
            "",
            run(app, &["cargo", "test", "--exclude", "beta"]),
            Want::Error("check `example`: --exclude can only be used together with --workspace: fix the command", "", false),
        ),
        (
            "empty: --manifest-path naming a manifest with no [package]",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "Cargo.toml"]),
            Want::Manifests(vec![]),
        ),
        (
            "--manifest-path git does not track",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "crates/gone/Cargo.toml"]),
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
        (
            "--manifest-path outside the repository",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "../elsewhere/Cargo.toml"]),
            Want::Error("check `example`: --manifest-path ../elsewhere/Cargo.toml: the path leaves the repository: fix the command", "", false),
        ),
        (
            "--manifest-path naming a manifest with neither table, in a workspace",
            with(workspace(members), "crates/odd/Cargo.toml", "[dependencies]\n"),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "crates/odd/Cargo.toml"]),
            Want::Error(
                "check `example`: crates/odd/Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix the \
                 manifest, or name the package with -p or `package`",
                "",
                false,
            ),
        ),
        (
            "--manifest-path naming a manifest with neither table, no workspace above",
            vec![file("odd/Cargo.toml", "[dependencies]\n")],
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "odd/Cargo.toml"]),
            Want::Error(
                "check `example`: odd/Cargo.toml has neither [package] nor [workspace], so cargo refuses it: fix the \
                 manifest, or name the package with -p or `package`",
                "",
                false,
            ),
        ),
        (
            "a name in two folders while a manifest is unparsable",
            with(with(workspace(members), "crates/dup/Cargo.toml", &plain("app")), "fixtures/broken/Cargo.toml", "[package\n"),
            "",
            run(app, &["cargo", "test", "-p", "app"]),
            Want::Error(
                "the package `app` is in both crates/app/Cargo.toml and crates/dup/Cargo.toml, and \
                 fixtures/broken/Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: fix them, or name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "a name in one folder while a manifest is unparsable",
            with(workspace(members), "fixtures/broken/Cargo.toml", "[package\n"),
            "",
            run(app, &["cargo", "test", "-p", "app"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "--workspace --exclude beta lists beta and what only it depends on",
            outside_reads(&[], &["ext/lib"], &[("ext/lib", &plain("lib"))]),
            "",
            run(app, &["cargo", "test", "--workspace", "--exclude", "beta"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/lib/Cargo.toml"]),
        ),
        (
            "--all with two excludes, one a glob: a member only beta depends on is listed when excluded too",
            outside_reads(&[], &["crates/solo"], &[("crates/solo", &plain("solo"))]),
            "",
            run(app, &["cargo", "test", "--all", "--exclude=beta", "--exclude", "s*"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/solo/Cargo.toml"]),
        ),
        (
            "--workspace --exclude beta: solo, built, is not listed though only beta depends on it",
            outside_reads(&[], &["crates/solo"], &[("crates/solo", &plain("solo"))]),
            "",
            run(app, &["cargo", "test", "--workspace", "--exclude", "beta"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml"]),
        ),
        (
            "plain --workspace with a member's dependency outside the repository",
            outside_reads(&["../far"], &[], &[]),
            "",
            run(app, &["cargo", "test", "--workspace"]),
            Want::Manifests(vec![]),
        ),
        (
            "--workspace --exclude beta with a --manifest-path git does not track",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "--workspace", "--exclude", "beta", "--manifest-path", "crates/gone/Cargo.toml"]),
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
        (
            "-p app -p beta with a --manifest-path outside the repository",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "-p", "app", "-p", "beta", "--manifest-path", "../elsewhere/Cargo.toml"]),
            Want::Error("check `example`: --manifest-path ../elsewhere/Cargo.toml: the path leaves the repository: fix the command", "", false),
        ),
        (
            "-p app with a --manifest-path git does not track",
            workspace(members),
            "",
            run("jin.toml", &["cargo", "test", "-p", "app", "--manifest-path", "crates/gone/Cargo.toml"]),
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
        (
            "a package cover with a --manifest-path git does not track",
            workspace(members),
            "",
            Check { run: ["cargo", "test", "--manifest-path", "../../gone/Cargo.toml"].map(str::to_owned).to_vec(), ..check("cargo", Cover::Package(Some("app".into())), app) },
            Want::Error(
                "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest",
                "",
                false,
            ),
        ),
        (
            "a nested workspace: its other members, not the top's",
            nested(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "tools/ws/a/Cargo.toml"]),
            Want::Manifests(vec!["tools/ws/c/Cargo.toml"]),
        ),
        (
            "a nested workspace under a top package: neither the top's members nor its Cargo.toml",
            nested(top_package),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "tools/ws/a/Cargo.toml"]),
            Want::Manifests(vec!["tools/ws/c/Cargo.toml"]),
        ),
        (
            "a check in a nested workspace, no --manifest-path: its other members, not the top's",
            with(nested(members), "tools/ws/a/tests/jin.toml", ""),
            "",
            run("tools/ws/a/tests/jin.toml", &["cargo", "test"]),
            Want::Manifests(vec!["tools/ws/c/Cargo.toml"]),
        ),
        (
            "a check under a folder with no workspace above it",
            vec![file("Cargo.toml", &plain("solo")), file("crates/app/Cargo.toml", &plain("app"))],
            "",
            check("cargo", package(), app),
            Want::Manifests(vec![]),
        ),
        (
            "no workspace: -p naming no package",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "-p", "gone"]),
            Want::Error("no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also", "", false),
        ),
        (
            "no workspace: --exclude without --workspace",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "--exclude", "mid"]),
            Want::Error("check `example`: --exclude can only be used together with --workspace: fix the command", "", false),
        ),
        (
            "no workspace: -p with no value",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "-p"]),
            Want::Error("check `example`: -p has no value: fix the command", "", false),
        ),
        (
            "no workspace: no package above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            run("tools/jin.toml", &["cargo", "test"]),
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: -p naming a package elsewhere, none above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            run("tools/jin.toml", &["cargo", "test", "-p", "app"]),
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: a package cover naming a package elsewhere, none above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            Check { cover: Cover::Package(Some("app".into())), ..run("tools/jin.toml", &["cargo", "test"]) },
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: --workspace with no package above the check file",
            vec![file("crates/app/Cargo.toml", &plain("app"))],
            "",
            run("tools/jin.toml", &["cargo", "test", "--workspace"]),
            Want::Error(
                "no Cargo.toml with a [package] at or above tools/jin.toml: name the package with `package`, -p or \
                 --manifest-path, or use a path cover",
                "",
                false,
            ),
        ),
        (
            "no workspace: --workspace in a plain package",
            vec![file("crates/app/Cargo.toml", &plain("app")), file(app, "")],
            "",
            run(app, &["cargo", "test", "--workspace"]),
            Want::Manifests(vec![]),
        ),
        (
            "a top member's manifest: the top's members, not the nested workspace's",
            nested(members),
            "",
            run("jin.toml", &["cargo", "test", "--manifest-path", "crates/app/Cargo.toml"]),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "crates/leaf/Cargo.toml"]),
        ),
        (
            "--workspace --exclude mid: app, built, depends on mid",
            workspace(members),
            "",
            run(app, &["cargo", "test", "--workspace", "--exclude", "mid"]),
            Want::Manifests(vec![]),
        ),
        (
            "an unparseable manifest met finding the package",
            with(workspace(members), "crates/app/Cargo.toml", "[package\n"),
            "",
            check("cargo", package(), app),
            Want::Error(
                "crates/app/Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "a name in no readable manifest while one is unparseable",
            with(workspace(members), "crates/leaf/Cargo.toml", "[package\n"),
            "",
            run(app, &["cargo", "test", "-p", "gone"]),
            Want::Error(
                "no readable Cargo.toml names the package `gone`, and crates/leaf/Cargo.toml is not valid TOML (",
                "), so the package cover cannot read it: fix them, or name the paths in covers, or add them with also",
                false,
            ),
        ),
        (
            "a read failure finding the package",
            workspace(members),
            "crates/app/Cargo.toml",
            check("cargo", package(), app),
            Want::Error(
                "crates/app/Cargo.toml could not be read (refused): check that git can read the repository, then run again",
                "",
                true,
            ),
        ),
        (
            "an outside member's path dependency outside the members",
            outside_reads(&[], &["ext/lib"], &[("ext/lib", &plain("lib"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/lib/Cargo.toml"]),
        ),
        (
            "a dependency the package shares with an outside member",
            outside_reads(&["vendor/shared"], &["vendor/shared"], &[("vendor/shared", &plain("shared"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml"]),
        ),
        (
            "a chain from an outside member",
            outside_reads(&[], &["ext/a"], &[("ext/a", to_b), ("ext/b", &plain("b"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/a/Cargo.toml", "ext/b/Cargo.toml"]),
        ),
        (
            "an outside member's dependency outside the repository is passed over",
            outside_reads(&[], &["../far", "ext/lib"], &[("ext/lib", &plain("lib"))]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/lib/Cargo.toml"]),
        ),
        (
            "an outside member's dependency with no Cargo.toml",
            with(outside_reads(&[], &["ghost"], &[]), "ghost/src/lib.rs", ""),
            "",
            check("cargo", package(), app),
            Want::Error(
                "the path dependency `d0` of crates/beta/Cargo.toml has no ghost/Cargo.toml git sees: name the paths in \
                 covers, or add them with also",
                "",
                false,
            ),
        ),
        (
            "the top reached as a dependency of an outside member",
            outside_reads(&[], &["."], &[]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml"]),
        ),
        (
            "a cycle from an outside member ends",
            outside_reads(&[], &["ext/a"], &[("ext/a", to_b), ("ext/b", to_a)]),
            "",
            check("cargo", package(), app),
            Want::Manifests(vec!["crates/beta/Cargo.toml", "ext/a/Cargo.toml", "ext/b/Cargo.toml"]),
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
