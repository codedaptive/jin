// codechi:test zut
use crate::Report;

const TOLD: &str = "Jin was told to stop; it ended 1 run and launched nothing more.";
const BOUND: &str = "the bound passed. cut";
const TOLD_SAVED: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
const TOLD_UNKEPT: &str = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is not kept.";
const BOUND_SAVED: &str = "the bound passed. cut. What finished is saved.";
const BOUND_UNKEPT: &str = "the bound passed. cut. What finished is not kept.";

macro_rules! held_line_rows {
    ($($name:ident: ($carried:expr, $now:expr, $told:expr, $bound:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report {
                exit: 4,
                receipt_written: $carried,
                findings: vec![BOUND.into()],
                held_endings: vec![(0, TOLD.into()), (1, BOUND.into())],
                refusal: Some(BOUND.into()),
                refusal_endings: vec![(Some(TOLD.into()), BOUND.into()), (None, TOLD.into())],
                ..Report::default()
            };
            report.complete_ending($now);
            assert_eq!(report.shown_findings().map(String::as_str).collect::<Vec<_>>(), [$told, BOUND, $bound]);
            assert_eq!(report.shown_refusal(), Some([TOLD, $bound, $told, BOUND].join("\n")));
            assert_eq!(report.findings, [BOUND]);
            assert_eq!(report.refusal.as_deref(), Some(BOUND));
        })+
    };
}

held_line_rows! {
    held_lines_say_saved: (None, Some(true), TOLD_SAVED, BOUND_SAVED),
    held_lines_say_not_kept: (None, Some(false), TOLD_UNKEPT, BOUND_UNKEPT),
    held_lines_keep_an_earlier_lost_save: (Some(false), Some(true), TOLD_UNKEPT, BOUND_UNKEPT),
    held_lines_wait_for_an_outcome: (None, None, TOLD, BOUND),
}
