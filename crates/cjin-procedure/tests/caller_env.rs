// codechi:test zit
mod stand_ins;
use stand_ins::{id, ran, Repo};

macro_rules! caller_env_cases {
    ($( $test:ident: ($initial_name:literal, $initial_value:expr, $next_value:expr, $full:literal, $file_change:literal, $expected:expr, $reason:expr) ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let mut repo = Repo::new();
                repo.edit("a/unreached.txt", "1");
                repo.base.insert("a/unreached.txt".into(), "1".into());
                if $initial_name {
                    repo.caller_env.push("FEATURE".into());
                }
                if let Some(value) = $initial_value {
                    repo.env.insert("FEATURE".into(), value.into());
                }
                let (first, proved) = repo.prove("zut", Some("a"), false, true);
                proved.unwrap();
                assert_eq!(ran(&first), [id("a/test_one.py"), id("a/test_three.py")], "{}", first.text());
                repo.caller_env = vec!["FEATURE".into()];
                if let Some(value) = $next_value {
                    repo.env.insert("FEATURE".into(), value.into());
                }
                if $file_change {
                    repo.edit("a/unreached.txt", "2");
                }
                let (report, proved) = repo.prove("zut", Some("a"), false, $full);
                proved.unwrap();
                assert_eq!(ran(&report), $expected, "{}", report.text());
                let reason: Option<&str> = $reason;
                if let Some(reason) = reason {
                    for test in &report.ran {
                        assert!(test.why.iter().any(|why| why.contains(reason)), "{:?}", test.why);
                        assert!(test.why.iter().all(|why| !why.contains("d1") && !why.contains("d2")), "{:?}", test.why);
                    }
                }
            }
        )+
    };
}

caller_env_cases! {
    caller_env_holds: (true, Some("d1"), Some("d1"), true, false, Vec::<String>::new(), None),
    caller_env_changed_value: (true, Some("d1"), Some("d2"), true, false, vec![id("a/test_one.py"), id("a/test_three.py")], None),
    caller_env_unset_then_set: (true, None::<&str>, Some("d2"), true, false, vec![id("a/test_one.py"), id("a/test_three.py")], None),
    caller_env_new_name: (false, None::<&str>, Some("d2"), true, false, vec![id("a/test_one.py"), id("a/test_three.py")], None),
    caller_env_selects_without_reached_file: (true, Some("d1"), Some("d2"), false, true, vec![id("a/test_one.py"), id("a/test_three.py")], Some("caller_env FEATURE changed")),
    caller_env_unchanged_unreached_file_control: (true, Some("d1"), Some("d1"), false, true, Vec::<String>::new(), None),
    caller_env_selects_with_no_file_changed: (true, Some("d1"), Some("d2"), false, false, vec![id("a/test_one.py"), id("a/test_three.py")], Some("caller_env FEATURE changed")),
    caller_env_added_name_selects: (false, None::<&str>, Some("d2"), false, false, vec![id("a/test_one.py"), id("a/test_three.py")], Some("caller_env FEATURE was added")),
}

#[test]
fn caller_env_receipt_no_longer_holds_naming_the_variable_not_its_value() {
    let mut repo = Repo::new();
    repo.caller_env.push("FEATURE".into());
    repo.env.insert("FEATURE".into(), "d1".into());
    repo.prove("zut", Some("a"), false, true).1.unwrap();
    repo.env.insert("FEATURE".into(), "d2".into());
    let (report, _) = repo.proven("zut", Some("a"));
    let text = report.text();
    assert!(text.contains("its receipt no longer holds (caller_env FEATURE changed)"), "{text}");
    assert!(!text.contains("d1") && !text.contains("d2"), "{text}");
}
