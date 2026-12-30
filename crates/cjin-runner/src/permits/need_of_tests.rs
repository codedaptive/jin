// codechi:test zut
use crate::need_of;
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeMap;
use std::time::Duration;

macro_rules! need_of_rows {
    ($($name:ident: ($durations:expr, $file_durations:expr, $selected:expr, $expected:expr)),* $(,)?) => {$ (
        #[test]
        fn $name() {
            let cases = ["a", "b", "missing"].map(|id| TestCase {
                id: id.into(), runner: "cargo".into(),
                kind: TestKind::Cargo { root: "pkg".into(), kind: "unit".into(), target: "lib".into(), name: id.into() },
            });
            let own: &[(&str, i64)] = $durations;
            let unowned: &[(&str, i64)] = $file_durations;
            let durations: BTreeMap<String, i64> = own.iter().map(|&(id, ms)| (String::from(id), ms)).collect();
            let file_durations: BTreeMap<String, i64> = unowned.iter().map(|&(file, ms)| (String::from(file), ms)).collect();
            let files: BTreeMap<String, String> = [("a", "pkg/src/real.rs"), ("b", "pkg/src/real.rs"), ("missing", "pkg/src/other.rs")]
                .into_iter().map(|(id, file)| (id.into(), file.into())).collect();
            let selected: Vec<_> = $selected.iter().map(|&i| &cases[i]).collect();
            assert_eq!(need_of(&durations, &file_durations, &files, &selected), Duration::from_millis($expected));
        }
    )*};
}

need_of_rows! {
    need_of_no_estimates: (&[] as &[(&str, i64)], &[] as &[(&str, i64)], &[0usize], 0),
    need_of_known: (&[("a", 300), ("b", 450)], &[], &[0, 1, 2], 750),
    need_of_negative: (&[("a", -300), ("b", 450)], &[], &[0, 1], 150),
    need_of_clamped: (&[("a", -500), ("b", 450)], &[], &[0, 1], 0),
    need_of_empty: (&[("a", 300)], &[("pkg/src/real.rs", 80)], &[] as &[usize], 0),
    need_of_one_case: (&[("a", 300)], &[("pkg/src/real.rs", 80), ("pkg/src/other.rs", 90)], &[0], 380),
    need_of_shared_file: (&[("a", 300), ("b", 450)], &[("pkg/src/real.rs", 80)], &[0, 1], 830),
    need_of_file_without_own_estimate: (&[], &[("pkg/src/other.rs", 90)], &[2], 90),
    need_of_distinct_files: (&[("a", 300)], &[("pkg/src/real.rs", 80), ("pkg/src/other.rs", 90)], &[0, 2], 470),
}
