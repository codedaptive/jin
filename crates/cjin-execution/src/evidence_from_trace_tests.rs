use cjin_rows::RunEvidence;
use cjin_tracer::Traced;
use std::path::PathBuf;

#[test]
fn evidence_from_trace_keeps_mutations_and_only_their_unresolved_names() {
    let run = Traced {
        created: [PathBuf::from("/repo/created")].into(),
        removed: [PathBuf::from("/repo/removed")].into(),
        renamed: [(PathBuf::from("/repo/after"), PathBuf::from("/repo/before"))].into(),
        unresolved_created: [PathBuf::from("/repo/created")].into(),
        unresolved_removed: [PathBuf::from("/repo/removed")].into(),
        unresolved_rename_from: [PathBuf::from("/repo/before")].into(),
        unresolved_rename_to: [PathBuf::from("/repo/after")].into(),
        unresolved: [PathBuf::from("/repo/failed-read")].into(),
        ..Default::default()
    };
    assert_eq!(crate::evidence_from_trace(&run), RunEvidence {
        created: [PathBuf::from("/repo/created")].into(),
        removed: [PathBuf::from("/repo/removed")].into(),
        renamed: [(PathBuf::from("/repo/after"), PathBuf::from("/repo/before"))].into(),
        unresolved: ["/repo/created", "/repo/removed", "/repo/before", "/repo/after"]
            .into_iter().map(PathBuf::from).collect(),
    });
}
