use super::{common_versions, RunnerConfig};

#[test]
fn only_asked_roots_of_this_runner_must_agree() {
    let runner = RunnerConfig {
        name: "r".into(), kind: "cargo".into(), roots: vec!["a".into(), "b".into()], program: None,
    };
    let expected = Some(vec![("rustc".into(), "1.80".into()), ("cargo".into(), "1.80".into())]);
    for (name, second, want) in [
        ("unasked", None, expected.clone()),
        ("same", Some(Ok("warning\ncargo 1.80\n".into())), expected),
        ("different", Some(Ok("cargo 1.81".into())), None),
        ("unknown", Some(Ok("garbage".into())), None),
        ("failed", Some(Err("fault".into())), None),
    ] {
        let mut asked = std::collections::HashMap::from([
            ("a".into(), Ok("cargo 1.80".into())), ("other".into(), Ok("cargo 1.82".into())),
        ]);
        if let Some(answer) = second {
            asked.insert("b".into(), answer);
        }
        assert_eq!(common_versions(Some("rustc 1.80"), &runner, &asked), want, "{name}");
    }
}
