// codechi:test zut
use crate::refused_roots::refused_roots;
use cjin_discovery::Refused;
use cjin_runner::StopKind;

#[test]
fn refused_roots_are_the_failed_and_faulted_roots_but_not_the_one_a_stop_cut() {
    let names = |names: &[&str]| names.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    for (label, visited, failed, tracer_faulted, unkept, stopped, expected) in [
        ("a failed root before the cut one", &["py:a", "py:b", "py:c"][..], &["py:b", "py:c"][..], &[][..], &[][..], Some("py:c"), vec!["py:b"]),
        ("an untraced root is refused", &["py:a", "py:b"][..], &["py:b"][..], &["py:a"][..], &[][..], Some("py:b"), vec!["py:a"]),
        ("a cut root alone is not refused", &["py:a"][..], &["py:a"][..], &[][..], &[][..], Some("py:a"), vec![]),
        ("every failed root when nothing was cut", &["py:a", "py:b"][..], &["py:a", "py:b"][..], &[][..], &[][..], None, vec!["py:a", "py:b"]),
        ("whole listings are not refused", &["py:a", "py:b"][..], &[][..], &[][..], &[][..], None, vec![]),
        ("an untraced root not kept is not refused", &["py:a", "py:b"][..], &[][..], &["py:a", "py:b"][..], &["py:a"][..], None, vec!["py:b"]),
    ] {
        let refused = Refused {
            visited: names(visited), failed: names(failed), tracer_faulted: names(tracer_faulted),
            unkept: unkept.iter().map(|source| (source.to_string(), String::new(), Vec::new())).collect(),
            stopped: stopped.map(|source| (source.to_string(), "cut".to_string(), StopKind::Bound)), ..Refused::default()
        };
        assert_eq!(refused_roots(&refused), expected, "{label}");
    }
}
