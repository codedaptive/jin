use checks::Kind;
use receipts::TimeAnswer;

use super::build_time_from::build_time_from;
use super::test_check::check;
use crate::text::RunLog;

/// One row: case name, check kind, runner, run words, log, and the answer the contract gives.
type Case<'a> = (&'a str, Kind, Option<&'a str>, &'a [&'a str], &'a [u8], TimeAnswer);

#[test]
fn build_time_contract_reports_only_observed_build_times_for_supported_test_runners() {
    let cargo = b"    Finished `test` profile [unoptimized + debuginfo] target(s) in 0.52s\n";
    let swift = b"Build complete! (8.71 sec)\n";
    let cases: &[Case] = &[
        ("cargo", Kind::Test, Some("cargo"), &["cargo", "test"], cargo, TimeAnswer::Measured(0.52)),
        ("swift", Kind::Test, Some("swift"), &["swift", "test"], swift, TimeAnswer::Measured(8.71)),
        ("cargo without finished", Kind::Test, Some("cargo"), &["cargo", "test"], b"error: could not compile\n", TimeAnswer::NotObserved),
        ("pytest", Kind::Test, Some("pytest"), &["pytest"], cargo, TimeAnswer::NotObserved),
        ("go", Kind::Test, Some("go"), &["go", "test"], cargo, TimeAnswer::NotObserved),
        ("vitest", Kind::Test, Some("vitest"), &["vitest"], cargo, TimeAnswer::NotObserved),
        ("junit", Kind::Test, Some("junit"), &["test"], cargo, TimeAnswer::NotObserved),
        ("command", Kind::Command, None, &["cargo", "test"], cargo, TimeAnswer::NotObserved),
        ("measure", Kind::Measure, None, &["measure"], cargo, TimeAnswer::NotObserved),
        ("drive", Kind::Drive, None, &["drive"], cargo, TimeAnswer::NotObserved),
        ("model", Kind::Model, None, &["model"], cargo, TimeAnswer::NotObserved),
        ("no runner", Kind::Test, None, &["cargo", "test"], cargo, TimeAnswer::NotObserved),
        ("unregistered runner", Kind::Test, Some("tap"), &["tap"], cargo, TimeAnswer::NotObserved),
    ];
    for (case, kind, runner, run, output, want) in cases {
        let text = String::from_utf8_lossy(output);
        let log = RunLog::text(&text);
        let got = build_time_from(&check(*kind, *runner, run), &log);
        match (got, want) {
            (TimeAnswer::Measured(got), TimeAnswer::Measured(want)) => {
                assert!((got - want).abs() < 1e-9, "{case}: got {got}, want {want}");
            }
            (got, want) => assert_eq!(&got, want, "{case}"),
        }
    }
}
