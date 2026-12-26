// codechi:test zut
use crate::Refused;
use cjin_rows::{Row, WT};
use cjin_runner::{RunError, StopKind};

#[test]
fn into_error_preserves_refusals_and_attaches_pending_inputs() {
    let inputs = vec![Row::new(WT, "left/out.rs", "hash")];
    let pending = RunError::Pending {
        message: "refused".into(), fault: Some("trace".into()), tracer_fault: true,
        tree_changed: true, retry_on_change: Some(vec![Row::new(WT, "retry.rs", "old")]),
        reads: vec![Row::new(WT, "previous.rs", "old")],
    };
    for (label, error, expected) in [
        ("pending", pending, RunError::Pending {
            message: "refused".into(), fault: Some("trace".into()), tracer_fault: true,
            tree_changed: true, retry_on_change: Some(vec![Row::new(WT, "retry.rs", "old")]),
            reads: vec![Row::new(WT, "left/out.rs", "hash")],
        }),
        ("fatal", RunError::Fatal("fatal".into()), RunError::Fatal("fatal".into())),
        ("bounded", RunError::Bounded { message: "bound".into(), stop: StopKind::Bound, kept: vec![None], fault: None },
            RunError::Bounded { message: "bound".into(), stop: StopKind::Bound, kept: vec![None], fault: None }),
    ] {
        assert_eq!(Refused { error, inputs: inputs.clone() }.into_error(), expected, "{label}");
    }
}
