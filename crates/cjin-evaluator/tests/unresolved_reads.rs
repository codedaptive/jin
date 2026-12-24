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
    let none = eval.rows_from_reads(&BTreeSet::new(), &BTreeMap::new(), &tracked, &BTreeSet::new());
    assert!(none.rows.is_empty() && none.untracked.is_empty() && none.outputs.is_empty(), "no read");
    let dropped = eval.rows_from_reads(&BTreeSet::from([PathBuf::from("/dev/null")]), &BTreeMap::new(), &tracked, &BTreeSet::new());
    assert!(dropped.rows.is_empty() && dropped.untracked.is_empty() && dropped.outputs.is_empty(), "dropped read");
    let reads = BTreeSet::from([PathBuf::from("/no-such-top/w/a.rs")]);
    let fault = catch_unwind(AssertUnwindSafe(|| eval.rows_from_reads(&reads, &BTreeMap::new(), &tracked, &BTreeSet::new())))
        .err()
        .and_then(|payload| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    assert!(fault.contains("internal: worktree top /no-such-top/w was not resolved"), "one read: {fault}");
    assert!(fault.contains(&error), "one read names the system error: {fault}");
}
