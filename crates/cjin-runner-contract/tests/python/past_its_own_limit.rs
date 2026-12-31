// codechi:test validation
use super::*;

#[test]
fn a_test_past_its_own_limit_is_its_error_though_its_files_run_finished() {
    fixture("pytest", &["sample/test_a.py"], |ctx| {
        let test = "import _pytest.timing as timing\n\ndef test_one():\n    real = timing.perf_counter\n    \
            timing.perf_counter = lambda: real() + 45.0\n\ndef test_two():\n    pass\n";
        std::fs::write(ctx.evaluator.top().join("sample/test_a.py"), test).unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = &ctx.config.runners[0];
        let one = TestCase::parse(ID, config).unwrap();
        let two = TestCase::parse("r:sample/test_a.py::test_two", config).unwrap();
        let runs = Pytest::new(ctx).run_file(&[&one, &two]).unwrap();
        let ms = runs[0].duration_ms.expect("pytest measures the test's own time");
        assert!(ms >= 45_000, "pytest's clock did not move: {ms} ms");
        assert_eq!(runs[0].outcome, "error", "a test that took 45 s of a 60 s file run passed: {ms} ms");
        assert!(runs[0].why.contains("30 s limit on one test") && runs[0].why.contains("slow"), "{}", runs[0].why);
        assert_passed(&runs[1]);
    });
}
