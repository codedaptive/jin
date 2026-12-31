// codechi:test zut
use super::left_reasons;
use crate::cases::{FileKind, Listed};
use crate::selection::Selection;
use cjin_cases::{TestCase, TestKind};

const REACHED: &str = "a file of its test target a/unit changed or was reached; Ting could not place it in a file";
const MAY: &str = "a file its test target a/unit may be built from changed or was reached; the call was stopped before its runner could say";

#[test]
fn left_reasons_say_may_be_built_only_when_nothing_surer_picks_the_test() {
    for (label, file, by_id, contains, unanswered, expected) in [
        ("only an answer the stop kept back", "a/unit/", false, false, true, vec![MAY]),
        ("a file the target holds", "a/unit/", false, true, true, vec![REACHED]),
        ("picked by its id", "a/unit/", true, false, true, vec!["picked"]),
        ("answered no", "a/unit/", false, false, false, vec![]),
        ("a test placed in a file", "a/unit/t.rs", false, false, true, vec![]),
    ] {
        let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
        let listed = Listed { case, file: file.into(), kind: FileKind::Product, holder: None };
        let mut picked = Selection::default();
        if by_id {
            Selection::add(&mut picked.ids, "py:t", "picked".into());
        }
        let why = left_reasons(&listed, &picked, &["shared/x.rs".to_string()], &|_, _| contains, &|_, _| unanswered);
        assert_eq!(why, expected, "{label}");
    }
}
