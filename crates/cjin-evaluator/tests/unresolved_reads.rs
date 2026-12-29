// codechi:test zit
use cjin_evaluator::Evaluator;
use cjin_rows::RowSource;
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

#[test]
fn rows_from_reads_on_an_unresolved_top_is_an_internal_fault_only_when_a_read_is_matched() {
    let top = Path::new("/no-such-top/w");
    let error = top.canonicalize().unwrap_err().to_string();
    let eval = Evaluator::new(top);
    let tracked = BTreeSet::from(["a.rs".to_string()]);
    let none = eval.rows_from_reads(&BTreeSet::new(), &BTreeMap::new(), &BTreeSet::new(), &tracked, &BTreeSet::new());
    assert!(none.rows.is_empty() && none.untracked.is_empty() && none.outputs.is_empty(), "no read");
    let dropped = eval.rows_from_reads(&BTreeSet::from([PathBuf::from("/dev/null")]), &BTreeMap::new(), &BTreeSet::new(), &tracked, &BTreeSet::new());
    assert!(dropped.rows.is_empty() && dropped.untracked.is_empty() && dropped.outputs.is_empty(), "dropped read");
    let reads = BTreeSet::from([PathBuf::from("/no-such-top/w/a.rs")]);
    let fault = catch_unwind(AssertUnwindSafe(|| eval.rows_from_reads(&reads, &BTreeMap::new(), &BTreeSet::new(), &tracked, &BTreeSet::new())))
        .err()
        .and_then(|payload| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    assert!(fault.contains("internal: worktree top /no-such-top/w was not resolved"), "one read: {fault}");
    assert!(fault.contains(&error), "one read names the system error: {fault}");
}

#[cfg(unix)]
#[test]
fn rows_from_reads_keeps_the_resolved_prefix_of_an_unsearchable_read() {
    use cjin_rows::{Row, UNREADABLE, WT};
    use std::os::unix::fs::{symlink, PermissionsExt};

    let tmp = tempfile::tempdir().unwrap();
    let top = tmp.path().canonicalize().unwrap();
    let locked = top.join("real/locked");
    std::fs::create_dir_all(&locked).unwrap();
    std::fs::write(locked.join("member"), "data").unwrap();
    symlink(top.join("real"), top.join("link")).unwrap();
    let permissions = std::fs::metadata(&locked).unwrap().permissions();
    std::fs::set_permissions(&locked, std::fs::Permissions::from_mode(0o000)).unwrap();
    let read = top.join("link/locked/member");
    let unsearchable = std::fs::metadata(&read).is_err();
    let eval = Evaluator::new(&top);
    let result = eval.rows_from_reads(&[read].into(), &BTreeMap::new(), &BTreeSet::new(), &BTreeSet::new(), &BTreeSet::new());
    std::fs::set_permissions(&locked, permissions).unwrap();
    assert!(unsearchable, "fixture must be unsearchable");
    assert_eq!(result.rows, vec![Row::new(WT, "real/locked/member", UNREADABLE)]);
    assert!(result.untracked.is_empty());
    assert!(result.outputs.is_empty());
}
