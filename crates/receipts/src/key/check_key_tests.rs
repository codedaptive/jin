use checks::{definition_with_numbers, read_checks, Check, CheckFile};
use sha2::{Digest, Sha256};

use crate::cover::{CoverEntry, EntryContent};

use super::{check_key, ReceiptKey};

const BASE: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncovers = [\"src/\"]\nignore = [\"Cargo.lock\"]\n\
    env = { MODE = \"fast\" }\nlevel = \"unit\"\n";

fn check(text: &str) -> (Check, Vec<CheckFile>) {
    let files = vec![CheckFile { path: "tensile.toml".into(), text: text.into() }];
    let read = read_checks(&files, &|_| true);
    assert_eq!(read.problems, Vec::new(), "{text}");
    (read.checks.into_iter().next().unwrap(), files)
}

fn file(path: &str, bytes: &str) -> CoverEntry {
    CoverEntry { path: path.into(), content: EntryContent::File { executable: false, bytes: bytes.into() } }
}

fn entries() -> Vec<CoverEntry> {
    vec![file("Cargo.lock", "lock 1"), file("src/a.rs", "fn a() {}"), file("src/b.rs", "fn b() {}")]
}

fn key(entries: &[CoverEntry], text: &str) -> ReceiptKey {
    let (check, files) = check(text);
    check_key(entries, &check, &files).unwrap()
}

/// Over the same entries, the check in `text` keys a different definition and the same code as the base check.
fn assert_definition_alone_changes(text: &str) {
    let before = key(&entries(), BASE);
    let after = key(&entries(), text);
    assert_ne!(after.definition, before.definition, "{text}");
    assert_eq!(after.code, before.code, "{text}");
}

/// The keys of the base entries and of `changed`, both under the base check.
fn key_with(changed: Vec<CoverEntry>) -> (ReceiptKey, ReceiptKey) {
    (key(&entries(), BASE), key(&changed, BASE))
}

#[test]
fn a_changed_run_changes_the_definition_only() {
    assert_definition_alone_changes(&BASE.replace("cargo test", "cargo test --release"));
}

#[test]
fn a_changed_env_value_changes_the_definition_only() {
    assert_definition_alone_changes(&BASE.replace("\"fast\"", "\"slow\""));
}

#[test]
fn a_changed_covers_changes_the_definition_only() {
    assert_definition_alone_changes(&BASE.replace("[\"src/\"]", "[\"src/\", \"lib/\"]"));
}

#[test]
fn a_changed_level_changes_the_definition_only() {
    assert_definition_alone_changes(&BASE.replace("\"unit\"", "\"integration\""));
}

#[test]
fn a_changed_measure_limit_changes_the_definition_only() {
    let measure = "[[check]]\nid = \"m\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { p50_ms = { max = 40 } }\n";
    let before = key(&entries(), measure);
    let after = key(&entries(), &measure.replace("max = 40", "max = 50"));
    assert_ne!(after.definition, before.definition);
    assert_eq!(after.code, before.code);
}

#[test]
fn a_non_measure_keys_its_plain_definition_hash() {
    let (check, files) = check(BASE);
    let digest = Sha256::digest(definition_with_numbers(&check, &[]));
    let expected = digest.iter().map(|b| format!("{b:02x}")).collect::<String>();
    assert_eq!(check_key(&entries(), &check, &files).unwrap().definition, expected);
}

#[test]
fn a_changed_covered_entry_changes_the_code_only() {
    let mut changed = entries();
    changed[1] = file("src/a.rs", "fn a() { 1 }");
    let (before, after) = key_with(changed);
    assert_ne!(after.code, before.code);
    assert_eq!(after.definition, before.definition);
}

#[test]
fn a_new_covered_entry_changes_the_code() {
    let mut changed = entries();
    changed.push(file("src/c.rs", "fn c() {}"));
    let (before, after) = key_with(changed);
    assert_ne!(after.code, before.code);
}

#[test]
fn entries_under_the_receipt_folders_leave_the_key_unchanged() {
    let mut changed = entries();
    changed.push(file("validation/tensile/a/6eaa04fe3e6e095c.json", "{}"));
    changed.push(file(".tensile/lock", "1"));
    let (before, after) = key_with(changed);
    assert_eq!(after, before);
}

#[test]
fn a_changed_ignored_entry_leaves_the_key_unchanged() {
    let mut changed = entries();
    changed[0] = file("Cargo.lock", "lock 2");
    let (before, after) = key_with(changed);
    assert_eq!(after, before);
}

#[test]
fn the_results_file_inside_the_covers_leaves_the_key_unchanged() {
    let junit = "[[check]]\nid = \"j\"\nrun = \"make test\"\ncovers = [\"src/\"]\nrunner = \"junit\"\n\
        results = \"src/report.xml\"\n";
    let before = key(&entries(), junit);
    for bytes in ["<testsuite/>", "<testsuite tests=\"2\"/>"] {
        let mut changed = entries();
        changed.push(file("src/report.xml", bytes));
        assert_eq!(key(&changed, junit), before, "{bytes}");
    }
}
