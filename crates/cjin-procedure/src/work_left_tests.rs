// codechi:test zut
use crate::work_left::work_left;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;

macro_rules! work_left_rows {
    ($($name:ident: ($roots:expr, $pending:expr, $expected:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let pending = if $pending {
                vec![(TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } }, vec![])]
            } else {
                vec![]
            };
            let report = Report { pending, ..Report::default() };
            assert_eq!(work_left(&$roots, &report), $expected);
        })+
    };
}

work_left_rows! {
    no_roots_or_pending: (Vec::<String>::new(), false, false),
    roots_only: (vec!["pytest:tests".into()], false, true),
    pending_only: (Vec::<String>::new(), true, true),
    roots_and_pending: (vec!["pytest:tests".into()], true, true),
}
