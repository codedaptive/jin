// codechi:test rit
use crate::fixture::Fixture;
use serde_json::Value;

impl Fixture {
    pub(super) fn run(&self, repo: &std::path::Path, args: &[&str], exit: i32) -> Value {
        let out = self.command().current_dir(repo).args(args).arg("--json").output().unwrap();
        assert_eq!(out.status.code(), Some(exit), "{out:?}");
        let value: Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|err| panic!("{err}: {out:?}"));
        assert_eq!(value["exit"], exit);
        for key in ["inventory", "answered", "ran", "remaining"] {
            assert!(value[key].is_u64(), "{key}: {value}");
        }
        for key in ["tests", "feedback", "findings"] {
            assert!(value[key].is_array(), "{key}: {value}");
        }
        assert!(value.get("refusal").is_some());
        value
    }
}
