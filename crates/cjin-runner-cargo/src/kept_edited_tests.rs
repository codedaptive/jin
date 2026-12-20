// codechi:test zut
use super::*;
use cjin_rows::{Reason, Row, UNCHECKED, WT};
use std::cell::RefCell;

#[test]
fn kept_edited_retains_only_reported_failures_and_forwards_the_fault() {
    let inputs = vec![Row::new(WT, "lib.rs", "hash")];
    let pending = |tree_changed, fault, reads| RunError::Pending {
        message: "lib.rs changed while cargo:two ran. Prove again when nothing is editing the tree.".into(),
        tree_changed, fault, reads, tracer_fault: false, retry_on_change: None,
    };
    let failed = "test one ... ok\ntest two ... FAILED\n---- two stdout ----\nassertion failed\nfailures:\n";
    let partial = || RunError::Partial(vec![None, Some(TestRun {
        reason: Some(Reason::Reported), outcome: "fail".into(), output: "assertion failed\n".into(),
        why: "lib.rs changed while cargo:two ran. Prove again when nothing is editing the tree.".into(),
        duration_ms: 0, rows: vec![Row::new(WT, "lib.rs", UNCHECKED)],
        leftovers: vec![], input_gap: 0, group: None, untracked: vec![],
    }), None]);
    for (label, edited, output, fault, expected, notes) in [
        ("edited failure", true, failed, None, partial(), vec![]),
        ("edited pass", true, "test one ... ok", None, pending(true, None, inputs.clone()), vec![]),
        ("no edit", false, failed, None, pending(false, None, inputs.clone()), vec![]),
        ("fault", true, failed, Some("trace".into()), partial(), vec!["trace"]),
    ] {
        let refused = Refused {
            error: pending(edited, fault, vec![]), inputs: inputs.clone(), output: output.into(),
            changed: if edited { vec!["lib.rs".into()] } else { vec![] },
        };
        let seen = RefCell::new(Vec::new());
        let actual = kept_edited(refused, &["one", "two", "three"], &|s| seen.borrow_mut().push(s.to_owned()));
        assert_eq!(actual, expected, "{label}");
        assert_eq!(seen.into_inner(), notes, "{label}");
    }
}
