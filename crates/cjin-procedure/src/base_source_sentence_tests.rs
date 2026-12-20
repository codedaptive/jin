// codechi:test zut
use crate::BaseSource;

#[test]
fn sentence_names_the_base_only_for_the_fork_point() {
    let cases = [
        ("given", BaseSource::Given, None),
        ("upstream", BaseSource::Upstream, None),
        (
            "fork point",
            BaseSource::ForkPoint { commit: "abc1234".into() },
            Some("no upstream: taken against the fork point from develop (abc1234); give --base <rev> to take another"),
        ),
        (
            "head",
            BaseSource::Head,
            Some("no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work"),
        ),
    ];
    for (name, source, expected) in cases {
        assert_eq!(source.sentence().as_deref(), expected, "{name}");
    }
}
