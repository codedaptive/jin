// codechi:test zit
mod stand_ins;

use cjin_rows::{Reason, Row, WT};
use cjin_store::{Observations, SavedRun};
use stand_ins::{id, Repo};

macro_rules! stored_reason {
    ($($name:ident: ($reason:expr, $json_reason:expr, $has_exit:expr)),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut repo = Repo::new();
            let test = id("a/test_one.py");
            repo.outcomes.retain(|id, _| id == &test);
            repo.outcomes.insert(test.clone(), "fail".into());
            repo.reaches.clear();
            repo.sparse = vec!["a/test_one.py".into()];
            repo.store.save_run(&SavedRun {
                test: &test, key: "stored", rows: &[Row::new(WT, "a/test_one.py", &repo.states["a/test_one.py"])],
                duration_ms: Some(1), platform: "test", outcome: "fail", reason: $reason,
                output: "failed", caller: "prove", group: None,
            }, &[]).unwrap();
            repo.edit("a/src.py", "2");
            let (report, result) = repo.prove("zut", Some("a"), false, false);
            result.unwrap();
            let text = report.text();
            assert_eq!(report.answered.len(), 1, "{text}");
            assert_eq!(report.answered[0].0.id, test, "{text}");
            assert_eq!(report.answered[0].1.outcome, "fail", "{text}");
            assert!(report.ran.is_empty(), "{text}");
            assert!(report.pending.is_empty(), "{text}");
            assert_eq!(text.contains("(exit 3)"), $has_exit, "{text}");
            if !$has_exit {
                assert!(!text.contains("(exit"), "{text}");
            }
            let json = report.json();
            assert!(json.contains($json_reason), "{json}");
        })+
    };
}

stored_reason! {
    stored_exit_reason: (Some(Reason::Exit(3)), "\"reason\":\"exit 3\"", true),
    stored_without_reason: (None, "\"reason\":null", false),
}
