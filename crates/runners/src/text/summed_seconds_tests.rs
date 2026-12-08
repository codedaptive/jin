use super::summed_seconds::summed_seconds;
use super::RunLog;

#[test]
fn build_time_contract_sums_recognized_lines_after_stripping_colour() {
    fn line_seconds(line: &str) -> Option<f64> {
        line.strip_prefix("seconds: ")?.parse().ok()
    }

    let cases = [
        ("no lines", "", None),
        ("two matches", "seconds: 1.25\nseconds: 2.5\n", Some(3.75)),
        ("colour", "\x1b[1mseconds: 0.52\x1b[0m\n", Some(0.52)),
        ("ignored lines", "other\nseconds: 1.25\nnot a time\n", Some(1.25)),
    ];
    for (case, output, want) in cases {
        match (summed_seconds(RunLog::text(output).plain_lines(), line_seconds), want) {
            (Some(got), Some(want)) => assert!((got - want).abs() < 1e-9, "{case}: got {got}, want {want}"),
            (got, want) => assert_eq!(got, want, "{case}"),
        }
    }
}
