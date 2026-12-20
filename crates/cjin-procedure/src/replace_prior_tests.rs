use super::*;
use cjin_cases::TestKind;

macro_rules! replacements {
    ($($name:ident: ($id:literal, $keys:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() {
            let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
            let prior = BTreeMap::from([($id.into(), Prior { outcome: None, keys: $keys })]);
            assert_eq!(replace_prior(&prior, &[(case, vec![])]), $expected);
        })+
    };
}

replacements! {
    selected: ("py:t", vec!["a".into(), "b".into()], vec![("py:t".into(), vec!["a".into(), "b".into()])]),
    not_selected: ("py:u", vec!["a".into()], vec![]),
    no_keys: ("py:t", vec![], vec![]),
}
