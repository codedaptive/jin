// codechi:test zut
use super::*;

#[test]
fn learned_versions() {
    let both = Some(vec![("rustc".into(), "1.84".into()), ("cargo".into(), "1.83".into())]);
    for (name, root, cargo, expected) in [
        ("both", "./a/b/", Some(Ok("cargo 1.83".into())), both),
        ("host only", "a/b", None, None),
        ("failed", "a/b", Some(Err(cjin_runner::RunFault::Failed("unavailable".into()))), None),
        ("unreadable", "a/b", Some(Ok("unknown".into())), None),
        ("other root", "a", Some(Ok("cargo 1.83".into())), None),
    ] {
        let answers = RootAnswers { rustc: Some(Ok("rustc 1.84".into())), cargo };
        assert_eq!(lookup(&[("a/b".into(), answers)].into(), Path::new(root)), expected, "{name}");
    }
}
