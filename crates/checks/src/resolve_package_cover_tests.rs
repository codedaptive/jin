use crate::test_reader::TestReader;
use crate::{resolve_package_cover, Check, Cover, EntryKind, FolderEntry, Kind, RepoReader};

type Entry = (String, EntryKind, Vec<u8>);

/// A `TestReader` whose listing of the folder `unlisted` fails with `could not list <folder>`.
struct UnlistingReader {
    inner: TestReader,
    unlisted: Option<&'static str>,
}

impl RepoReader for UnlistingReader {
    fn read_file(&self, path: &str) -> Result<Vec<u8>, String> {
        self.inner.read_file(path)
    }

    fn list_folder(&self, folder: &str) -> Result<Vec<FolderEntry>, String> {
        match self.unlisted {
            Some(unlisted) if unlisted == folder => Err(format!("could not list {folder}")),
            _ => self.inner.list_folder(folder),
        }
    }
}

/// A check with its id, file, cover and runner set, run `true` and kind test; the rest as `Check::new` leaves them.
fn cover_check(package: Option<&str>, runner: &str, file: &str) -> Check {
    Check {
        runner: Some(runner.into()),
        ..Check::new(
            "example".into(),
            file.into(),
            vec!["true".into()],
            Kind::Test,
            Cover::Package(package.map(str::to_owned)),
        )
    }
}

fn file(path: &str, text: &str) -> Entry {
    (path.into(), EntryKind::File, text.as_bytes().to_vec())
}

/// A workspace where app depends on mid by path; leaf, and twin in two folders, are not depended on.
fn workspace(app_manifest: &str) -> Vec<Entry> {
    vec![
        file("Cargo.toml", "[workspace]\nmembers = [\"crates/*\"]\n"),
        file("crates/app/Cargo.toml", app_manifest),
        file("crates/app/tests/jin.toml", ""),
        file("crates/leaf/Cargo.toml", "[package]\nname = \"leaf\"\n"),
        file("crates/mid/Cargo.toml", "[package]\nname = \"mid\"\n"),
        file("new/twin/Cargo.toml", "[package]\nname = \"twin\"\n"),
        file("old/twin/Cargo.toml", "[package]\nname = \"twin\"\n"),
    ]
}

/// A run that names nothing.
const PLAIN: &[&str] = &["true"];

/// A case's name, the cover's `package`, the runner, the run's words, the app manifest, the path the reader refuses
/// to read, the folder it fails to list, and the expected message (a prefix when it ends in `(`) and whether it is a
/// read failure.
type Row = (
    &'static str,
    Option<&'static str>,
    &'static str,
    &'static [&'static str],
    &'static str,
    &'static str,
    Option<&'static str>,
    String,
    bool,
);

#[test]
fn resolve_package_cover_says_whether_an_error_is_a_read_failure() {
    let fix = "name the paths in covers, or add them with also";
    let read_fix = "check that git can read the repository, then run again";
    let app = "[package]\nname = \"app\"\n[dependencies]\nmid = { path = \"../mid\" }\n";
    let rows: [Row; 9] = [
        ("own manifest refused", None, "cargo", PLAIN, app, "crates/app/Cargo.toml", None,
            format!("crates/app/Cargo.toml could not be read (refused): {read_fix}"), true),
        ("path dependency unlisted", None, "cargo", PLAIN, app, "", Some("crates/mid"), "could not list crates/mid".into(), true),
        ("top unlisted", None, "cargo", PLAIN, app, "", Some("."), "could not list .".into(), true),
        ("named scan meets a refused manifest", Some("mid"), "cargo", PLAIN, app, "crates/leaf/Cargo.toml", None,
            format!("crates/leaf/Cargo.toml could not be read (refused): {read_fix}"), true),
        ("missing package", Some("gone"), "cargo", PLAIN, app, "", None,
            format!("no Cargo.toml git sees has a package named `gone`: {fix}"), false),
        ("bad TOML on the way", None, "cargo", PLAIN, "[package\n", "", None, "crates/app/Cargo.toml is not valid TOML (".into(), false),
        ("two folders with the name", Some("twin"), "cargo", PLAIN, app, "", None,
            format!("the package `twin` is in both new/twin/Cargo.toml and old/twin/Cargo.toml: {fix}"), false),
        ("a package cover with a --manifest-path git does not track", Some("mid"), "cargo",
            &["cargo", "test", "--manifest-path", "../../gone/Cargo.toml"], app, "", None,
            "check `example`: --manifest-path names crates/gone/Cargo.toml, which git does not track: track the manifest".into(), false),
        ("runner not cargo", None, "junit", PLAIN, app, "", None,
            "check `example` has covers = \"package\", which only the cargo runner can read: use a path cover".into(), false),
    ];
    let mut failures = Vec::new();
    for (name, package, runner, run, app_manifest, refused, unlisted, message, read_failure) in rows {
        let inner = TestReader { entries: workspace(app_manifest), refused: vec![refused] };
        let reader = UnlistingReader { inner, unlisted };
        let run = run.iter().map(|word| (*word).to_owned()).collect();
        let check = Check { run, ..cover_check(package, runner, "crates/app/tests/jin.toml") };
        let got = resolve_package_cover(&check, &reader);
        let ok = match &got {
            Err(e) if message.ends_with('(') => e.to_string().starts_with(&message) && e.is_read_failure() == read_failure,
            Err(e) => e.to_string() == message && e.is_read_failure() == read_failure,
            Ok(_) => false,
        };
        if !ok {
            failures.push(format!("{name}: got {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn resolve_package_cover_gives_the_package_its_path_dependencies_and_the_top_files() {
    let app = "[package]\nname = \"app\"\n[dependencies]\nmid = { path = \"../mid\" }\n";
    let reader = TestReader { entries: workspace(app), refused: vec![] };
    let got = resolve_package_cover(&cover_check(None, "cargo", "crates/app/tests/jin.toml"), &reader);
    assert_eq!(got, Ok(vec!["Cargo.toml".to_owned(), "crates/app".to_owned(), "crates/mid".to_owned()]));
}
