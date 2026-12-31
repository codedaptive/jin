// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::{RowSource, RunEvidence, ABSENT, LIST, STAT, WT};
use std::path::Path;
use std::time::SystemTime;

fn started_after_setup(paths: impl IntoIterator<Item = impl AsRef<Path>>) -> SystemTime {
    let deadline = paths.into_iter().map(|path| {
        let metadata = std::fs::metadata(path).unwrap();
        let modified = metadata.modified().unwrap();
        #[cfg(unix)]
        let changed = {
            use std::os::unix::fs::MetadataExt;
            SystemTime::UNIX_EPOCH + std::time::Duration::new(
                u64::try_from(metadata.ctime()).unwrap(), u32::try_from(metadata.ctime_nsec()).unwrap(),
            )
        };
        #[cfg(not(unix))]
        let changed = modified;
        (modified + cjin_rows::change_margin(modified)).max(changed + cjin_rows::change_margin(changed))
    }).max().unwrap();
    while SystemTime::now() <= deadline {
        std::thread::yield_now();
    }
    SystemTime::now()
}

fn absent_case(scenario: &str) -> Option<String> {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(WT, "src/probe");
    assert_eq!(row.hash, ABSENT);
    let probe = top.join("src/probe");
    let mut evidence = RunEvidence::default();
    match scenario {
        "foreign sibling" => std::fs::write(top.join("src/other"), "data").unwrap(),
        "parent removed" => std::fs::remove_dir(top.join("src")).unwrap(),
        "foreign probe" => std::fs::write(&probe, "data").unwrap(),
        "own probe" | "unresolved probe" => {
            std::fs::write(&probe, "data").unwrap();
            evidence.created.insert(probe.clone());
            if scenario == "unresolved probe" { evidence.unresolved.insert(probe); }
        }
        _ => unreachable!(),
    }
    evaluator.changed_since(&[row], SystemTime::UNIX_EPOCH, Some(&evidence))
}

macro_rules! absent_case {
    ($name:ident, $scenario:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!(absent_case($scenario), $expected);
        }
    };
}

absent_case!(absent_with_foreign_sibling_holds, "foreign sibling", None);
absent_case!(absent_with_parent_removed_by_foreign_holds, "parent removed", None);
absent_case!(absent_probe_appearing_by_foreign_changes, "foreign probe", Some("src/probe".into()));
absent_case!(absent_probe_made_by_run_holds, "own probe", None);
absent_case!(absent_probe_with_unresolved_creation_changes, "unresolved probe", Some("src/probe".into()));

#[test]
fn absent_under_regular_file_holds() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::write(top.join(".gitignore"), "ignored").unwrap();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(WT, ".gitignore/conda-meta/history");
    assert_eq!(row.hash, ABSENT);
    assert_eq!(evaluator.changed_since(&[row], SystemTime::UNIX_EPOCH, Some(&RunEvidence::default())), None);
}

#[test]
fn absent_under_replaced_parent_holds_but_its_listing_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("holder")).unwrap();
    let evaluator = Evaluator::new(&top);
    let child = evaluator.now(WT, "holder/missing");
    let folder = evaluator.now(LIST, "holder");
    assert_eq!(child.hash, ABSENT);
    std::fs::remove_dir(top.join("holder")).unwrap();
    std::fs::write(top.join("holder"), "replacement").unwrap();
    let evidence = RunEvidence::default();
    assert_eq!(evaluator.changed_since(&[child], SystemTime::UNIX_EPOCH, Some(&evidence)), None);
    assert_eq!(evaluator.changed_since(&[folder], SystemTime::UNIX_EPOCH, Some(&evidence)), Some("holder".into()));
}

#[cfg(unix)]
#[test]
fn absent_probe_that_cannot_be_looked_at_changes() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(WT, "probe");
    assert_eq!(row.hash, ABSENT);
    std::os::unix::fs::symlink("probe", top.join("probe")).unwrap();
    assert_eq!(evaluator.changed_since(&[row], SystemTime::UNIX_EPOCH, Some(&RunEvidence::default())), Some("probe".into()));
}

#[test]
fn absent_under_git_excluded_folder_changed_by_foreign_holds() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join(".ccting")).unwrap();
    let evaluator = Evaluator::new(&top).with_ignored(&[".ccting".to_string()].into());
    let row = evaluator.now(WT, ".ccting/conda-meta/history");
    assert_eq!(row.hash, ABSENT);
    std::fs::write(top.join(".ccting/index"), "foreign update").unwrap();
    assert_eq!(evaluator.changed_since(&[row], SystemTime::UNIX_EPOCH, Some(&RunEvidence::default())), None);
}

fn outside_case(kind: &str) -> Option<String> {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().canonicalize().unwrap();
    let top = root.join("repo");
    std::fs::create_dir(&top).unwrap();
    let path = root.join("outside");
    let name = path.to_string_lossy().into_owned();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(kind, &name);
    assert_eq!(row.hash, ABSENT);
    std::fs::write(path, "foreign").unwrap();
    evaluator.changed_since(&[row], SystemTime::UNIX_EPOCH, Some(&RunEvidence::default()))
}

#[test]
fn undeclared_outside_wt_is_never_judged() {
    assert_eq!(outside_case(WT), None);
}

#[test]
fn undeclared_outside_stat_is_never_judged() {
    assert_eq!(outside_case(STAT), None);
}

fn after_transient_name(traced: bool, unresolved: bool) -> Option<String> {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(LIST, "src");
    let transient = top.join("src/transient");
    std::fs::write(&transient, "data").unwrap();
    std::fs::remove_file(&transient).unwrap();
    let mut evidence = RunEvidence::default();
    if unresolved {
        evidence.created.insert(transient.clone());
        evidence.unresolved.insert(transient);
    }
    evaluator.changed_since(&[row], SystemTime::UNIX_EPOCH, traced.then_some(&evidence))
}

macro_rules! transient_evidence_case {
    ($name:ident, $traced:expr, $unresolved:expr) => {
        #[test]
        fn $name() {
            assert_eq!(after_transient_name($traced, $unresolved), None);
        }
    };
}

transient_evidence_case!(changed_since_transient_with_empty_evidence, true, false);
transient_evidence_case!(changed_since_untraced_run_with_identical_names, false, false);
transient_evidence_case!(changed_since_transient_unresolved, true, true);

fn after_own_creation(extra: bool) -> Option<String> {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(LIST, "src");
    let start = started_after_setup([top.join("src")]);
    assert_eq!(evaluator.changed_since(std::slice::from_ref(&row), start, Some(&RunEvidence::default())), None);
    let own = top.join("src/own");
    std::fs::write(&own, "data").unwrap();
    if extra {
        std::fs::write(top.join("src/other"), "data").unwrap();
    }
    let evidence = RunEvidence { created: [own].into(), ..Default::default() };
    evaluator.changed_since(&[row], start, Some(&evidence))
}

#[test]
fn changed_since_folder_with_an_unexplained_extra_name() {
    assert_eq!(after_own_creation(true), Some("src".into()));
}

#[test]
fn changed_since_folder_with_own_created_name_is_kept() {
    assert_eq!(after_own_creation(false), None);
}

#[test]
fn round3_ignored_names_do_not_change_visible_listing() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let folder = top.join("src");
    std::fs::create_dir(&folder).unwrap();
    std::fs::write(folder.join("keep"), "tracked").unwrap();
    std::fs::write(folder.join("ignored"), "ignored").unwrap();
    let tracked = std::collections::BTreeSet::from(["src/keep".to_string()]);
    let visible = cjin_tree::CommitTree::from_paths(tracked.iter());
    let evaluator = Evaluator::with_visible(&top, visible, &tracked);
    let row = evaluator.now(LIST, "src");
    assert_eq!(row.hash, cjin_tree::names_hash([("keep", None)]));
    let started = started_after_setup([&folder]);
    assert_eq!(evaluator.changed_since(&[row], started, Some(&RunEvidence::default())), None);
}

#[cfg(unix)]
#[test]
fn round3_unreadable_regular_file_created_by_run_holds() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let probe = top.join("probe");
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(WT, "probe");
    assert_eq!(row.hash, ABSENT);
    let started = SystemTime::now();
    std::fs::write(&probe, "created by run").unwrap();
    std::fs::set_permissions(&probe, std::fs::Permissions::from_mode(0o000)).unwrap();
    assert!(std::fs::metadata(&probe).unwrap().is_file());
    assert_eq!(std::fs::File::open(&probe).unwrap_err().kind(), std::io::ErrorKind::PermissionDenied);
    let mut evidence = RunEvidence::default();
    evidence.created.insert(probe.clone());
    let changed = evaluator.changed_since(&[row], started, Some(&evidence));
    std::fs::set_permissions(&probe, std::fs::Permissions::from_mode(0o600)).unwrap();
    assert_eq!(changed, None);
}

#[test]
fn changed_since_read_file_moved() {
    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    std::fs::create_dir(top.join("src")).unwrap();
    let file = top.join("src/input");
    std::fs::write(&file, "before").unwrap();
    let evaluator = Evaluator::new(&top);
    let row = evaluator.now(WT, "src/input");
    let start = started_after_setup([&file]);
    let evidence = RunEvidence::default();
    assert_eq!(evaluator.changed_since(std::slice::from_ref(&row), start, Some(&evidence)), None);
    std::fs::write(&file, "after").unwrap();
    std::fs::write(&file, "before").unwrap();
    assert_eq!(evaluator.changed_since(&[row], start, Some(&evidence)), Some("src/input".into()));
}
