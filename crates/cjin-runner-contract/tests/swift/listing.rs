// codechi:test rit
use super::*;

#[test]
fn swift_lists_xctest_and_swift_testing_and_refuses_a_gone_id() {
    listed(|Listed { ctx, runner, found, case, .. }| {
        let mut tests = found.tests.clone();
        tests.sort();
        let mut want = [ID, BAD, MORE, TESTING, SCALES].map(String::from).to_vec();
        want.sort();
        assert_eq!(tests, want, "the extension's test is placed in the extension's file");
        let platform = ctx.evaluator.now(cjin_rows::DECL, "platform");
        assert!(found.rows.contains(&platform), "{:?}", found.rows);
        match runner.run(&case(&format!("{ID}_missing"))) {
            Err(RunError::Gone { message }) => assert!(message.contains("testCents_missing"), "{message}"),
            other => panic!("expected a gone test: {other:?}"),
        }
    });
}
