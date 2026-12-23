// codechi:test zut
use crate::{ran_line_tests::row, Answer, Report};

macro_rules! cases {
    ($($name:ident: ($answered:expr, $ran:expr, $prior:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut report = Report {
                answered: ["fail", "pass", "skipped", "disputed", "error"].map(|outcome| {
                    (row(outcome).case, Answer { outcome: outcome.into(), result_id: "abc".into(), message: String::new() })
                }).into(),
                ran: ["fail", "skipped", "pass", "error", "fail"].map(row).into(),
                stop_line: $prior.map(String::from),
                ..Report::default()
            };
            report.first_stop($answered, $ran);
            assert_eq!(report.stop_line.as_deref(), $expected);
        })+
    };
}

cases! {
    stored_before_ran: (1, 0, None::<&str>, Some("answered disputed py:t (result abc)")),
    first_new_run: (6, 1, None::<&str>, Some("ran error 0.12s py:t")),
    beyond_both: (6, 6, None::<&str>, None),
    keep_earlier_stop: (0, 0, Some("build failed"), Some("build failed")),
}
