// codechi:test zut
use crate::Judge;
use std::time::Instant;

#[test]
fn only_a_build_is_judged_against_the_bound() {
    let end = Instant::now();
    for (name, judge, deadline, expected) in [
        ("a build with a bound", Judge::Build, Some(end), Some(end)),
        ("a build with no bound", Judge::Build, None, None),
        ("an answer with a bound", Judge::Answer, Some(end), None),
        ("an answer with no bound", Judge::Answer, None, None),
    ] {
        assert_eq!(judge.bound(deadline), expected, "{name}");
    }
}
