// codechi:test zut
use crate::Refused;
use cjin_rows::{Row, WT};
use cjin_runner::{Ending, RunError, StopKind, Unkept};

#[test]
fn into_error_preserves_refusals_and_attaches_pending_inputs() {
    let inputs = vec![Row::new(WT, "left/out.rs", "hash")];
    let pending = RunError::from(Ending::Pending {
        message: "refused".into(), fault: Some("trace".into()), tracer_fault: true,
        unkept: Some(Unkept::Changed("x".into())), retry_on_change: Some(vec![Row::new(WT, "retry.rs", "old")]),
        reads: vec![Row::new(WT, "previous.rs", "old")],
    });
    for (label, error, expected) in [
        ("pending", pending, RunError::from(Ending::Pending {
            message: "refused".into(), fault: Some("trace".into()), tracer_fault: true,
            unkept: Some(Unkept::Changed("x".into())), retry_on_change: Some(vec![Row::new(WT, "retry.rs", "old")]),
            reads: vec![Row::new(WT, "left/out.rs", "hash")],
        })),
        ("fatal", RunError::from(Ending::Fatal("fatal".into())), RunError::from(Ending::Fatal("fatal".into()))),
        ("bounded", RunError::from(Ending::Bounded { message: "bound".into(), stop: StopKind::Bound }).with_kept(vec![None]),
            RunError::from(Ending::Bounded { message: "bound".into(), stop: StopKind::Bound }).with_kept(vec![None])),
    ] {
        assert_eq!(Refused { error, inputs: inputs.clone(), launched: None }.into_error(), expected, "{label}");
    }
}
