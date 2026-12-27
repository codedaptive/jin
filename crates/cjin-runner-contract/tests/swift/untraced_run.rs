// codechi:test rit
use super::*;

#[test]
fn swift_runs_xctest_and_swift_testing_untraced_by_exact_id() {
    listed(|Listed { ctx, runner, found, case, config, tracer, top, log, .. }| {
        let platform = ctx.evaluator.now(cjin_rows::DECL, "platform");
        let result = runner.run(&case(ID)).unwrap();
        assert_passed(&result);
        for name in ["FEATURE", "SSH_AUTH_SOCK"] {
            assert!(result.rows.contains(&ctx.evaluator.now(cjin_rows::ENV, name)), "{name}: {:?}", result.rows);
        }
        assert!(result.rows.contains(&platform), "{:?}", result.rows);
        let (_, _, members) = result.group.clone().expect("the files the test target is built from");
        let source = ctx.evaluator.now(cjin_rows::WT, "sample/Sources/Core/Price.swift");
        assert!(members.contains(&source), "{members:?}");
        let new = ctx.evaluator.now(cjin_rows::WT, "sample/Sources/Core/Extra.swift");
        assert!(!members.contains(&new), "untracked source in the target: {members:?}");
        assert_eq!(result.untracked, ["sample/Sources/Core/Extra.swift"]);
        assert!(found.rows.contains(&new), "{:?}", found.rows);
        assert!(!ctx.state.join("swift/holders/sample.json").exists());
        assert!(!ctx.state.join("swift/described/sample.json").exists());
        assert!(!members.iter().any(|r| r.name.ends_with("Package.resolved") || r.name == "swift.log"), "{members:?}");
        assert!(!result.rows.iter().any(|r| r.kind == cjin_rows::WT), "an untraced run claims reads: {:?}", result.rows);
        grouped::check_group(&runner, config, ID, BAD);
        assert_passed(&runner.run(&case(MORE)).unwrap());
        assert_passed(&runner.run(&case(TESTING)).unwrap());
        let scales = runner.run(&case(SCALES)).unwrap();
        assert_passed(&scales);
        let listing = runner.list(config, "sample/Tests/CoreTests/RoundTests.swift").unwrap();
        assert_eq!(listing.tests, [TESTING, SCALES], "a listing of one file names only its tests");
        assert!(runner.notes().iter().any(|n| n == cjin_runner_swift::UNTRACED), "{:?}", runner.notes());
        assert!(tracer.calls.lock().unwrap().is_empty(), "a Swift run was traced");
        assert!(!top.join("sample/.build").exists(), "SwiftPM built into the checkout");
        let calls = fs::read_to_string(&log).unwrap();
        assert!(calls.lines().any(|l| l.starts_with("build --build-tests --scratch-path")), "{calls}");
        assert!(!calls.lines().any(|l| l.starts_with("build ") && l.contains("--jobs")),
            "a Swift build was given a jobs count: {calls}");
        assert!(!calls.contains("--disable-sandbox"), "SwiftPM's sandbox was switched off: {calls}");
        assert_eq!(calls.lines().filter(|l| l.starts_with("build ")).count(), 1, "{calls}");
        let mut tests = found.tests.clone();
        tests.sort();
        let mut want = [ID, BAD, MORE, TESTING, SCALES].map(String::from).to_vec();
        want.sort();
        assert_eq!(tests, want, "the extension's test is placed in the extension's file");
        assert!(found.rows.contains(&platform), "{:?}", found.rows);
        match runner.run(&case(&format!("{ID}_missing"))) {
            Err(RunError { ending: Ending::Gone { message }, .. }) => assert!(message.contains("testCents_missing"), "{message}"),
            other => panic!("expected a gone test: {other:?}"),
        }
    });
}
