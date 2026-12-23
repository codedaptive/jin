// codechi:test zit
mod stand_ins;

use stand_ins::Repo;

#[test]
fn prove_reports_one_reason_for_a_changed_built_folder() {
    let mut repo = Repo::new();
    let test = "py:a/test_one.py::test_one";
    repo.listing_rows = true;
    repo.built_lists.insert(test.into(), vec!["a/data".into()]);
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/data".into(), "1".into());
    }
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    assert!(first.ran.iter().any(|run| run.case.id == test), "{}", first.text());

    for file in ["a/data/one.py", "a/data/two.py", "a/data/three.py"] {
        repo.edit(file, "1");
    }
    repo.edit("a/data", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    let run = report.ran.iter().find(|run| run.case.id == test).expect("test was selected");
    let reasons: Vec<&str> = run.why.iter().map(String::as_str)
        .filter(|why| why.starts_with("it is built from the files of a/data,")).collect();
    assert_eq!(reasons, ["it is built from the files of a/data, and 3 changed files lie under it"]);
    for file in ["one.py", "two.py", "three.py"] {
        assert!(run.why.iter().all(|why| !why.contains(file)), "{:?}", run.why);
    }
}

#[test]
fn own_folder_reason_counts_direct_and_nested_changes_together() {
    let mut repo = Repo::new();
    let test = "py:a/test_one.py::test_one";
    repo.listing_rows = true;
    repo.built_lists.insert(test.into(), vec!["a/data".into()]);
    for states in [&mut repo.states, &mut repo.base] {
        states.insert("a/data".into(), "1".into());
    }
    let (first, proved) = repo.prove("zut", Some("a"), false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());

    repo.edit("a/data/one.py", "1");
    repo.edit("a/data/sub/two.py", "1");
    repo.edit("a/data", "2");
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    let run = report.ran.iter().find(|run| run.case.id == test).expect("test was selected");
    let reasons: Vec<&str> = run.why.iter().map(String::as_str)
        .filter(|why| why.starts_with("it is built from the files of a/data,")).collect();
    assert_eq!(reasons, ["it is built from the files of a/data, and 2 changed files lie under it"]);
}

enum Change {
    Edit,
    Add,
    RecordedRead,
}

fn root_folder_reason(change: Change, files: &[&str], listing_changed: bool, expected: &[&str]) {
    let mut repo = Repo::new();
    let test = "py:top/test_all.py::test_all";
    repo.listing_rows = true;
    repo.built_lists.insert(test.into(), vec![".".into()]);
    repo.ignored_files.push(".".into());
    repo.edit(".", "1");
    if matches!(change, Change::RecordedRead) {
        repo.reads.insert(test.into(), vec!["a/x.rs".into()]);
    }
    if !matches!(change, Change::Add) {
        for file in files {
            repo.states.insert((*file).into(), "1".into());
            repo.base.insert((*file).into(), "1".into());
        }
    }
    let (first, proved) = repo.prove("rit", None, false, true);
    assert!(proved.is_ok(), "{proved:?} {}", first.text());
    assert!(first.ran.iter().any(|run| run.case.id == test), "{}", first.text());

    for file in files {
        repo.edit(file, "2");
    }
    if listing_changed {
        repo.edit(".", "2");
    }
    let (report, proved) = repo.prove("rit", None, false, false);
    assert!(proved.is_ok(), "{proved:?} {}", report.text());
    let runs: Vec<_> = report.ran.iter().filter(|run| run.case.id == test).collect();
    assert_eq!(runs.len(), 1, "{}", report.text());
    if !matches!(change, Change::Edit) {
        assert_eq!(runs[0].why, expected, "{}", report.text());
        return;
    }
    let reasons: Vec<&str> = runs[0].why.iter().map(String::as_str)
        .filter(|why| why.starts_with("it is built from the files of .,")).collect();
    assert_eq!(reasons, expected, "{}", report.text());
    if !listing_changed {
        assert_eq!(runs[0].why, ["reaches zone:a, which changed"], "{}", report.text());
    }
}

macro_rules! root_folder_cases {
    ($( $name:ident: ($change:ident, $files:expr, $changed:expr, $expected:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            root_folder_reason(Change::$change, $files, $changed, $expected);
        })+
    };
}

root_folder_cases! {
    root_and_nested_listing_changed: (Edit, &["Cargo.toml", "a/x.rs"], true,
        &["it is built from the files of ., and 2 changed files lie under it"]),
    root_and_nested_listing_unchanged: (Edit, &["Cargo.toml", "a/x.rs"], false, &[]),
    nested_only_listing_changed: (Edit, &["a/x.rs", "a/sub/y.rs"], true,
        &["it is built from the files of ., and 2 changed files lie under it"]),
    nested_only_listing_unchanged: (Edit, &["a/x.rs", "a/sub/y.rs"], false, &[]),
    nested_add_new_top_folder: (Add, &["c/new.rs"], true,
        &["it is built from the files of ., and 1 changed file lies under it"]),
    nested_recorded_read_listing_unchanged: (RecordedRead, &["a/x.rs"], false,
        &["reaches zone:a, which changed", "an earlier run read a/x.rs"]),
}
