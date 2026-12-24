// codechi:test zit
mod stand_ins;
use cjin_store::SetAside;
use stand_ins::Repo;

macro_rules! named_cases {
    ($($name:ident: ($call:expr, $level:literal, $set:expr, $ok:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            if $set {
                repo.set_aside = Some(SetAside {
                    old: "/r/.cjin/store.db".into(),
                    new: "/r/.cjin/store-2.db".into(),
                });
            }
            let (report, result) = $call(&repo, $level);
            assert_eq!(result.is_ok(), $ok, "{result:?}");
            let expected = if $set {
                Some(("/r/.cjin/store.db".into(), "/r/.cjin/store-2.db".into()))
            } else {
                None
            };
            assert_eq!(report.set_aside, expected);
            let text = report.text();
            let lines: Vec<_> = text.lines().filter(|line| line.starts_with("store set aside:")).collect();
            let expected_lines = if $set {
                vec!["store set aside: /r/.cjin/store.db is no longer read; results are kept in /r/.cjin/store-2.db"]
            } else {
                vec![]
            };
            assert_eq!(lines, expected_lines, "{text}");
        })+
    };
}

named_cases! {
    prove_set_aside: (|repo: &Repo, level| repo.prove(level, None, false, false), "zut", true, true),
    prove_tool_fault: (|repo: &Repo, level| repo.prove(level, None, false, false), "bad", true, false),
    prove_no_set_aside: (|repo: &Repo, level| repo.prove(level, None, false, false), "zut", false, true),
    proven_set_aside: (|repo: &Repo, level| repo.proven(level, None), "zut", true, true),
    proven_tool_fault: (|repo: &Repo, level| repo.proven(level, None), "bad", true, false),
    proven_no_set_aside: (|repo: &Repo, level| repo.proven(level, None), "zut", false, true),
}
