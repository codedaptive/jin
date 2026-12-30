// codechi:test validation
use super::*;

#[test]
fn swift_reports_an_edit_after_the_build_as_pending_and_a_rebuild_fails() {
    listed(|Listed { ctx, runner, case, ting, top, log, .. }| {
        fs::write(top.join(FILES[4].0), FILES[4].1.replace("n * 100)", "(n == 2 ? 0 : n * 100))")).unwrap();
        let edited = runner.run(&case(SCALES)).unwrap_err();
        assert!(matches!(&edited, RunError { ending: Ending::Pending { message, unkept: Some(cjin_runner::Unkept::Changed(_)), .. }, .. } if message.contains("changed after the Swift build")), "{edited:?}");
        tracer_fake::settle(top, Some(ctx.state));
        let rebuilt = Swift::new(ctx, Some(ting));
        let failing = rebuilt.run(&case(SCALES)).unwrap();
        assert_eq!(failing.outcome, "fail", "one argument failed: {}", failing.output);
        assert!(failing.output.contains("Expectation failed"), "{}", failing.output);
        let calls = fs::read_to_string(&log).unwrap();
        let folders: std::collections::BTreeSet<&str> = calls.lines().filter(|l| l.starts_with("build "))
            .filter_map(|l| l.split_whitespace().nth(3)).collect();
        assert_eq!(folders.len(), 2, "the build after the edit reused the first build's folder: {calls}");
    });
}
