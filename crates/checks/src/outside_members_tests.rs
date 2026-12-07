use crate::test_reader::TestReader;
use crate::{outside_members, Check, Cover, EntryKind, Kind};

pub(crate) type Entry = (String, EntryKind, Vec<u8>);

pub(crate) fn file(path: &str, text: &str) -> Entry {
    (path.into(), EntryKind::File, text.as_bytes().to_vec())
}

/// Members under `crates/`, with the top Cargo.toml `top`: app depends on mid by path; beta and leaf on nothing.
pub(crate) fn workspace(top: &str) -> Vec<Entry> {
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
pub(crate) fn outside_reads(app_deps: &[&str], beta_deps: &[&str], more: &[(&str, &str)]) -> Vec<Entry> {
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
pub(crate) fn check(runner: &str, cover: Cover, file: &str) -> Check {
    Check { runner: Some(runner.into()), ..Check::new("example".into(), file.into(), vec!["true".into()], Kind::Test, cover) }
}

/// `entries` with the file at `path` holding `text`, in place of the one there or added.
pub(crate) fn with(entries: Vec<Entry>, path: &str, text: &str) -> Vec<Entry> {
    let mut entries: Vec<Entry> = entries.into_iter().filter(|(at, _, _)| at != path).collect();
    entries.push(file(path, text));
    entries
}

/// `workspace(top)` with a nested workspace at `tools/ws` whose members are `a`, `./b/` and `c`, a depending on b.
pub(crate) fn nested(top: &str) -> Vec<Entry> {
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
pub(crate) fn run(file: &str, run: &[&str]) -> Check {
    Check { run: run.iter().map(|word| (*word).to_owned()).collect(), ..check("cargo", Cover::Package(None), file) }
}

/// What `outside_members` gives: the manifests, or an error as its message's start and end (the whole message when
/// the end is empty) and whether it is a read failure.
#[derive(Debug)]
pub(crate) enum Want {
    Manifests(Vec<&'static str>),
    Error(&'static str, &'static str, bool),
}

/// A case's name, the entries, the path the reader refuses to read, the check, and what it gives.
pub(crate) type Row = (&'static str, Vec<Entry>, &'static str, Check, Want);

/// The top Cargo.toml of a virtual workspace whose members are `crates/*`.
#[allow(non_upper_case_globals)] // lower case so the rows moved out of one table keep their text
pub(crate) const members: &str = "[workspace]\nmembers = [\"crates/*\"]\n";

/// The check file in the app member.
#[allow(non_upper_case_globals)] // lower case so the rows moved out of one table keep their text
pub(crate) const app: &str = "crates/app/tests/jin.toml";

/// A package cover naming no package.
pub(crate) fn package() -> Cover {
    Cover::Package(None)
}

/// The manifest of a package named `name` and nothing else.
pub(crate) fn plain(name: &str) -> String {
    format!("[package]\nname = \"{name}\"\n")
}

/// Runs each row through `outside_members` and fails naming every row that does not give what it wants.
pub(crate) fn assert_rows(rows: Vec<Row>) {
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
