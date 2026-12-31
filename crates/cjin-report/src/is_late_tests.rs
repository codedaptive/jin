use crate::{LateFault, Report};
use cjin_cases::ToolFault;
use std::time::Instant;

macro_rules! is_late_rows {
    ($($name:ident: ($late:expr, $reason:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report::default();
            if $late {
                report.add_late_fault(LateFault {
                    fault: ToolFault::new("wait-error", "retry"), met: Instant::now(),
                });
            }
            assert_eq!(report.is_late($reason), $expected);
        })+
    };
}

is_late_rows! {
    no_late_fault: (false, "wait-error", false),
    same_reason: (true, "wait-error", true),
    other_reason: (true, "listing-error", false),
}
