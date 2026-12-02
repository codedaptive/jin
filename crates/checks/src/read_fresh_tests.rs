use toml::de::DeTable;

use crate::read_fresh::read_fresh;
use crate::value_error::ValueError;
use crate::Kind;

#[test]
fn read_fresh_defaults_a_measure_to_true_and_refuses_it_false() {
    let refused = ValueError {
        at: 8,
        what: "a measure is always run fresh; `fresh = false` is not allowed".to_string(),
        fix: "remove fresh = false".to_string(),
    };
    let cases = [
        ("", Kind::Measure, Some(true), vec![]),
        ("", Kind::Test, None, vec![]),
        ("fresh = true", Kind::Measure, Some(true), vec![]),
        ("fresh = false", Kind::Test, Some(false), vec![]),
        ("fresh = false", Kind::Measure, Some(false), vec![refused]),
    ];
    for (text, kind, fresh, errors) in cases {
        let doc = DeTable::parse(text).unwrap();
        let mut found = Vec::new();
        assert_eq!((read_fresh(doc.get_ref(), kind, &mut found), found), (fresh, errors), "{text} {kind:?}");
    }
}
