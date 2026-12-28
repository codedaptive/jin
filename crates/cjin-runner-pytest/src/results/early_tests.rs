use super::*;

#[test]
fn early_error_row_gives_the_error_line() {
    let case = TestCase {
        id: "pytest:one".into(), runner: "pytest".into(), kind: TestKind::Pytest { node: "one".into() },
    };
    let output = "    @pytest.fixture\n    def broken():\n>       raise RuntimeError(\"boom\")\nE       RuntimeError: boom\n\ntest_a.py:5: RuntimeError";
    let reports = Reports::from([("one".into(), ("error".into(), output.into(), 1, Default::default()))]);
    let Some(RunError { ending: Ending::Partial, kept, .. }) = early(&[&case], &reports) else { panic!() };
    let row = kept[0].as_ref().unwrap();
    assert_eq!(row.why, "RuntimeError: boom");
    assert_eq!(row.output, output);
}
