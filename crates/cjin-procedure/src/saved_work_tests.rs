// codechi:test zut
use crate::saved_work::saved_work;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Ran;
use std::collections::BTreeSet;

macro_rules! saved_work_rows {
    ($($name:ident: $listings:expr, $run:expr, $expected:expr $(, $stage:literal)?);+ $(;)?) => {
        $(#[test]
        fn $name() {
            let ran = $run.into_iter().map(|(outcome, result_id): (&str, &str)| Ran {
                case: TestCase {
                    id: "py:a/test_one.py::test_one".into(),
                    runner: "py".into(),
                    kind: TestKind::Pytest { node: "a/test_one.py::test_one".into() },
                },
                outcome: outcome.into(),
                why_error: String::new(),
                reason: None,
                seconds: Some(0.0),
                result_id: result_id.into(),
                output: String::new(),
                rows: vec![],
                reads: vec![],
                compiled: BTreeSet::new(),
                why: vec![],
                duration_ms: Some(0),
                file_duration_ms: None,
                started: std::time::UNIX_EPOCH,
                started_monotonic: std::time::Instant::now(),
                ended_at: std::time::UNIX_EPOCH,
                ended_monotonic: std::time::Instant::now(),
                evidence: Default::default(),
                tests_left: vec![],
                staged_run: None,
            }).collect::<Vec<_>>();
            $(let mut ran = ran; ran[0].staged_run = Some($stage.into());)?
            assert_eq!(saved_work($listings, &ran), $expected);
        })+
    };
}

saved_work_rows! {
    nothing_saved: 0, Vec::<(&str, &str)>::new(), false;
    listing_saved: 1, Vec::<(&str, &str)>::new(), true;
    result_saved: 0, vec![("pass", "r1")], true;
    provisional_result_is_not_progress: 0, vec![("pass", "r1")], false, "stage-a";
    result_not_saved: 0, vec![("pass", "")], false;
    kept_skip_is_not_saved: 0, vec![("skipped", "r2")], false;
}
