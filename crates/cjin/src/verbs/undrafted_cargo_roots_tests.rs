use super::undrafted_cargo_roots::undrafted_cargo_roots;
use cjin_cases::{RunnerConfig, TestRoot};

fn runner(name: &str, kind: &str, roots: &[&str]) -> RunnerConfig {
    RunnerConfig { name: name.into(), kind: kind.into(), roots: roots.iter().map(|r| TestRoot::from(*r)).collect(), program: None }
}

#[test]
fn names_only_the_left_out_roots_of_cargo_runners() {
    let runners = [runner("rs", "cargo", &["crates/a", "crates/b"]), runner("py", "pytest", &["py/tests"])];
    for (left_out, expected) in [
        (vec!["rs:crates/b", "py:py/tests"], vec!["rs:crates/b"]),
        (vec!["py:py/tests"], vec![]),
        (vec![], vec![]),
        (vec!["rs:crates/a", "rs:crates/b"], vec!["rs:crates/a", "rs:crates/b"]),
    ] {
        let left_out: Vec<String> = left_out.into_iter().map(String::from).collect();
        let named: Vec<String> = undrafted_cargo_roots(&runners, &left_out).into_iter().collect();
        assert_eq!(named, expected, "{left_out:?}");
    }
}
