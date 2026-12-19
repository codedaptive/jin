use super::{common_versions, RunnerConfig};

#[test]
fn only_asked_roots_of_this_runner_must_agree() {
    let runner = RunnerConfig {
        name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None,
    };
    let expected = Some(vec![("rustc".into(), "1.80".into()), ("cargo".into(), "1.80".into())]);
    let pair = |rustc: &str, cargo: &str| Ok((rustc.to_owned(), cargo.to_owned()));
    for (name, second, want) in [
        ("unasked", None, expected.clone()),
        ("same", Some(pair("rustc 1.80", "warning\ncargo 1.80\n")), expected),
        ("different", Some(pair("rustc 1.80", "cargo 1.81")), None),
        ("different rustc", Some(pair("rustc 1.81", "cargo 1.80")), None),
        ("unknown", Some(pair("rustc 1.80", "garbage")), None),
        ("failed", Some(Err("fault".into())), None),
    ] {
        let mut asked = std::collections::HashMap::from([
            ("a".into(), pair("rustc 1.80", "cargo 1.80")), ("other".into(), pair("rustc 1.82", "cargo 1.82")),
        ]);
        if let Some(answer) = second {
            asked.insert("b".into(), answer);
        }
        assert_eq!(common_versions(&runner, &asked), want, "{name}");
    }
}
