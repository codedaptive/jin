use checks::{Check, Cover, Kind};

use super::command_cover;
use super::command_input::CommandInput::{Covered, Outside};

#[test]
fn command_cover_extends_only_also_with_distinct_covered_paths() {
    let mut check = Check::new("test".into(), "jin.toml".into(), vec!["sh".into()], Kind::Command, Cover::Repository);
    check.also = vec!["tools".into()];
    for (inputs, also) in [
        (vec![], vec!["tools"]),
        (vec![Outside { entry: "../x".into(), full: "/x".into() }], vec!["tools"]),
        (vec![Covered("tools".into()), Covered("a".into()), Covered("a".into())], vec!["tools", "a"]),
        (vec![Covered("b".into()), Covered("a".into())], vec!["tools", "b", "a"]),
    ] {
        let mut expected = check.clone();
        expected.also = also.into_iter().map(str::to_owned).collect();
        assert_eq!(command_cover(&check, &inputs), expected, "{inputs:?}");
    }
}
