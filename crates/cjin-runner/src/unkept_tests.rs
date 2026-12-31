// codechi:test zut
use crate::{Ending, RunError, Unkept};

#[test]
fn a_file_named_like_the_late_reports_reason_stays_a_changed_file() {
    for (sent, other) in [
        (Unkept::Changed("LateReports".into()), Unkept::LateReports),
        (Unkept::LateReports, Unkept::Changed("LateReports".into())),
    ] {
        let error = RunError::from(Ending::Pending {
            message: "waiting".into(), fault: None, tracer_fault: false,
            unkept: Some(sent.clone()), retry_on_change: None, reads: vec![],
        });
        let Ending::Pending { unkept, .. } = error.ending else { panic!("{sent:?}: not pending") };
        assert_eq!(unkept, Some(sent.clone()), "{sent:?}");
        assert_ne!(unkept, Some(other), "{sent:?}");
    }
}
