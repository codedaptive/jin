use crate::agreed_versions;

#[test]
fn every_answer_must_be_known_and_equal() {
    let pair = |python: &str, pytest: &str| Some(vec![
        ("python".into(), python.to_owned()), ("pytest".into(), pytest.to_owned()),
    ]);
    let known = || pair("3.13", "8.3");
    for (answers, expected) in [
        (vec![], None),
        (vec![None], None),
        (vec![known()], Some(vec![("python".into(), "3.13".into()), ("pytest".into(), "8.3".into())])),
        (vec![known(), known()], Some(vec![("python".into(), "3.13".into()), ("pytest".into(), "8.3".into())])),
        (vec![None, known()], None),
        (vec![known(), None], None),
        (vec![known(), None, known()], None),
        (vec![known(), pair("3.12", "8.3"), known()], None),
        (vec![known(), pair("3.13", "8.4")], None),
    ] {
        assert_eq!(agreed_versions(answers.clone()), expected, "{answers:?}");
    }
}
