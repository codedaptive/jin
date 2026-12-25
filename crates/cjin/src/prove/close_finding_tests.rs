// codechi:test zut
use super::close_finding;

#[test]
fn close_finding_stands_before_the_line_that_ends_the_call() {
    let close = "call not closed: locked";
    let not_kept = "store not ready, results not kept: x";
    let nothing_run = "store not ready, nothing run: x";
    let stop = "cjin was told to stop: it ended 1 run and launched nothing more; what finished is saved.";
    for (name, before, unclosed, after) in [
        ("no close", vec!["a", not_kept], None, vec!["a", not_kept]),
        ("no cause line", vec!["a", "b"], Some(close), vec!["a", "b", close]),
        ("results not kept", vec!["a", not_kept], Some(close), vec!["a", close, not_kept]),
        ("nothing run", vec!["a", nothing_run], Some(close), vec!["a", close, nothing_run]),
        ("a line after the cause", vec!["a", not_kept, "b"], Some(close), vec!["a", close, not_kept, "b"]),
        ("told to stop", vec!["a", stop], Some(close), vec!["a", close, stop]),
        ("told to stop before results not kept", vec!["a", stop, not_kept], Some(close), vec!["a", close, stop, not_kept]),
        ("results not kept before told to stop", vec!["a", not_kept, stop], Some(close), vec!["a", close, not_kept, stop]),
    ] {
        let mut findings: Vec<String> = before.into_iter().map(str::to_owned).collect();
        close_finding(&mut findings, unclosed.map(str::to_owned));
        assert_eq!(findings, after, "{name}");
    }
}
