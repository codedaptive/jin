// codechi:test zut
use super::close_finding;

#[test]
fn close_finding_stands_before_the_line_that_ends_the_call() {
    let close = "call not closed: locked";
    let not_kept = "store not ready, results not kept: x";
    let nothing_run = "store not ready, nothing run: x";
    let stop = "Jin was told to stop; it ended 1 run and launched nothing more.";
    let core_stop = "Jin was told to stop; 1 run ended. Run the same command again to do the work.";
    let bound = "the bound passed; tests left: py:t (1).";
    for (name, before, unclosed, after) in [
        ("no close", vec!["a", not_kept], None, vec!["a", not_kept]),
        ("no cause line", vec!["a", "b"], Some(close), vec!["a", "b", close]),
        ("results not kept", vec!["a", not_kept], Some(close), vec!["a", close, not_kept]),
        ("nothing run", vec!["a", nothing_run], Some(close), vec!["a", close, nothing_run]),
        ("a line after the cause", vec!["a", not_kept, "b"], Some(close), vec!["a", close, not_kept, "b"]),
        ("told to stop", vec!["a", stop], Some(close), vec!["a", close, stop]),
        ("core told", vec!["a", core_stop], Some(close), vec!["a", close, core_stop]),
        ("core bound", vec!["a", bound], Some(close), vec!["a", close, bound]),
        ("told to stop before results not kept", vec!["a", stop, not_kept], Some(close), vec!["a", close, stop, not_kept]),
        ("results not kept before told to stop", vec!["a", not_kept, stop], Some(close), vec!["a", close, not_kept, stop]),
    ] {
        let mut findings: Vec<String> = before.into_iter().map(str::to_owned).collect();
        close_finding(&mut findings, unclosed.map(str::to_owned));
        assert_eq!(findings, after, "{name}");
    }
}
