use checks::Cover;
use receipts::{code_hash, CoverEntry, CoverRules, EntryContent};

use super::cover_check::cover_check;
use super::covered_hash::covered_hash;
use super::entries_reader::EntriesReader;

fn file(path: &str, executable: bool, bytes: &[u8]) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::file(executable, bytes.to_vec()) }
}

fn hash(entries: &[CoverEntry], check: &checks::Check) -> String {
    covered_hash(entries, &EntriesReader::new(entries), check).expect("a cover that resolves")
}

fn src_check(runner: Option<&str>) -> checks::Check {
    cover_check(Cover::Paths(vec!["src".into()]), runner)
}

#[test]
fn it_is_code_hash_over_the_covered_subset() {
    let entries = [file("README", false, b"r"), file("src/a.rs", false, b"a"), file("srcx/b.rs", false, b"b")];
    let expected = code_hash(&[file("src/a.rs", false, b"a")], &CoverRules::default());
    assert_eq!(hash(&entries, &src_check(None)), expected);
}

#[test]
fn an_entry_outside_a_path_cover_leaves_it_unchanged() {
    let base = [file("src/a.rs", false, b"a")];
    let more = [file("src/a.rs", false, b"a"), file("docs/x.md", false, b"x")];
    assert_eq!(hash(&more, &src_check(None)), hash(&base, &src_check(None)));
}

#[test]
fn a_changed_results_file_leaves_it_unchanged() {
    let mut check = cover_check(Cover::Repository, None);
    check.results = Some("out/results.xml".into());
    let before = [file("src/a.rs", false, b"a"), file("out/results.xml", false, b"<old/>")];
    let after = [file("src/a.rs", false, b"a"), file("out/results.xml", false, b"<new/>")];
    assert_eq!(hash(&after, &check), hash(&before, &check));
}

#[test]
fn a_changed_covered_file_or_executable_bit_changes_it() {
    let check = src_check(None);
    let original = hash(&[file("src/a.rs", false, b"a")], &check);
    assert_ne!(hash(&[file("src/a.rs", false, b"b")], &check), original);
    assert_ne!(hash(&[file("src/a.rs", true, b"a")], &check), original);
}

#[test]
fn a_pinning_file_changes_it_for_a_cargo_check_only() {
    let base = [file("src/a.rs", false, b"a")];
    let pinned = [file("src/a.rs", false, b"a"), file("Cargo.lock", false, b"lock")];
    let cargo = src_check(Some("cargo"));
    let junit = src_check(Some("junit"));
    assert_ne!(hash(&pinned, &cargo), hash(&base, &cargo));
    assert_eq!(hash(&pinned, &junit), hash(&base, &junit));
}

#[test]
fn ignore_drops_a_covered_file_unless_also_names_it() {
    let base = [file("src/a.rs", false, b"a")];
    let more = [file("src/a.rs", false, b"a"), file("src/notes.md", false, b"n")];
    let mut ignoring = src_check(None);
    ignoring.ignore = vec!["*.md".into()];
    assert_eq!(hash(&more, &ignoring), hash(&base, &ignoring));
    ignoring.also = vec!["src/notes.md".into()];
    assert_ne!(hash(&more, &ignoring), hash(&base, &ignoring));
}

#[test]
fn a_package_cover_hashes_its_package_and_path_dependencies_only() {
    let manifest = |folder: &str, deps: &str| file(&format!("{folder}/Cargo.toml"), false, deps.as_bytes());
    let tree = |app: &[u8], core: &[u8], other: &[u8]| {
        vec![
            file("README.md", false, b"r"),
            manifest("app", "[package]\nname = \"app\"\n[dependencies]\ncore = { path = \"../core\" }\n"),
            file("app/src/lib.rs", false, app),
            manifest("core", "[package]\nname = \"core\"\n"),
            file("core/src/lib.rs", false, core),
            manifest("other", "[package]\nname = \"other\"\n"),
            file("other/src/lib.rs", false, other),
        ]
    };
    let check = cover_check(Cover::Package(Some("app".into())), Some("cargo"));
    let base = hash(&tree(b"a", b"c", b"o"), &check);
    let rows = [
        ("an unrelated package changed", tree(b"a", b"c", b"O"), true),
        ("a top-level .md file changed", { let mut t = tree(b"a", b"c", b"o"); t[0] = file("README.md", false, b"R"); t }, true),
        ("the package changed", tree(b"A", b"c", b"o"), false),
        ("its path dependency changed", tree(b"a", b"C", b"o"), false),
    ];
    let failures: Vec<&str> =
        rows.iter().filter(|(_, entries, same)| (hash(entries, &check) == base) != *same).map(|row| row.0).collect();
    assert!(failures.is_empty(), "{failures:?}");
    let entries = tree(b"a", b"c", b"o");
    let missing = cover_check(Cover::Package(Some("gone".into())), Some("cargo"));
    assert_eq!(
        covered_hash(&entries, &EntriesReader::new(&entries), &missing),
        Err("no Cargo.toml git sees has a package named `gone`: name the paths in covers, or add them with also".into())
    );
}

#[test]
fn a_package_cover_at_the_top_hashes_the_whole_repository() {
    let tree = |docs: &[u8]| {
        vec![
            file("Cargo.toml", false, b"[package]\nname = \"app\"\n"),
            file("src/lib.rs", false, b"l"),
            file("docs/x.txt", false, docs),
        ]
    };
    let check = cover_check(Cover::Package(Some("app".into())), Some("cargo"));
    assert_ne!(hash(&tree(b"x"), &check), hash(&tree(b"X"), &check));
}
