use std::collections::BTreeMap;

use crate::{Check, Cover, Kind};

#[test]
fn new_keeps_the_given_fields_and_defaults_the_rest() {
    let check = Check::new(
        "unit".into(),
        "sub/jin.toml".into(),
        vec!["cargo".into(), "test".into()],
        Kind::Command,
        Cover::Paths(vec!["src".into()]),
    );

    assert_eq!(check.id, "unit");
    assert_eq!(check.file, "sub/jin.toml");
    assert_eq!(check.line, 1);
    assert_eq!(check.col, 1);
    assert_eq!(check.run, vec!["cargo", "test"]);
    assert_eq!(check.kind, Kind::Command);
    assert_eq!(check.runner, None);
    assert_eq!(check.cover, Cover::Paths(vec!["src".into()]));
    assert_eq!(check.starts, None);
    assert_eq!(check.also, Vec::<String>::new());
    assert_eq!(check.outside, Vec::<String>::new());
    assert_eq!(check.ignore, Vec::<String>::new());
    assert_eq!(check.env, BTreeMap::<String, String>::new());
    assert_eq!(check.caller_env, Vec::<String>::new());
    assert_eq!(check.tools, Vec::<String>::new());
    assert_eq!(check.level, None);
    assert_eq!(check.limit_secs, None);
    assert_eq!(check.idle_secs, 600);
    assert_eq!(check.results, None);
    assert_eq!(check.broken_when, Vec::<String>::new());
    assert_eq!(check.platforms, Vec::<String>::new());
    assert_eq!(check.fresh, None);
    assert!(!check.parallel);
    assert!(!check.flaky_ok);

    // A file would work out the started file from this run (if the repository has it) and make a measure fresh; new
    // does not, and a runner is left unset as well.
    let measure = Check::new(
        "speed".into(),
        "jin.toml".into(),
        vec!["scripts/itest.sh".into()],
        Kind::Measure,
        Cover::Repository,
    );
    assert_eq!(measure.runner, None);
    assert_eq!(measure.starts, None);
    assert_eq!(measure.fresh, None);
}
