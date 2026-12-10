use checks::MeasureNumber;
use receipts::{Number, Outcome, Verdict};

use super::measure_outcome::measure_outcome;
use crate::text::RunLog;

const PRINTED: &str = "p50_ms=12.5 ms\nqps=950 req/s\nextra=42 widgets\nnoise line\n  depth=3\nqps=1 again\n";

fn named(name: &str, min: Option<f64>, max: Option<f64>) -> MeasureNumber {
    MeasureNumber { name: name.to_string(), min, max }
}

fn outcome(verdict: Verdict, reason: &str, exit_code: Option<i32>) -> Outcome {
    Outcome { verdict, reason: reason.to_string(), exit_code }
}

fn number(name: &str, value: f64, unit: &str) -> Number {
    Number { name: name.to_string(), value, unit: unit.to_string() }
}

/// One case: its label, the command's outcome, the run's output, the numbers named, and the outcome and numbers
/// expected.
struct Row {
    label: &'static str,
    given: Outcome,
    output: &'static str,
    named: Vec<MeasureNumber>,
    want: (Outcome, Vec<Number>),
}

#[test]
fn measure_outcome_reads_the_named_numbers() {
    let proven = || outcome(Verdict::Proven, "", Some(0));
    let rows = vec![
        Row {
            label: "every number printed, extras ignored, units kept",
            given: proven(),
            output: PRINTED,
            named: vec![named("qps", Some(900.0), None), named("p50_ms", None, Some(15.0)), named("depth", None, None)],
            want: (
                proven(),
                vec![number("qps", 950.0, "req/s"), number("p50_ms", 12.5, "ms"), number("depth", 3.0, "")],
            ),
        },
        Row {
            label: "one past max",
            given: proven(),
            output: PRINTED,
            named: vec![named("p50_ms", None, Some(10.0))],
            want: (
                outcome(Verdict::Failed, "p50_ms is 12.5 ms, above its max 10", Some(0)),
                vec![number("p50_ms", 12.5, "ms")],
            ),
        },
        Row {
            label: "one under min",
            given: proven(),
            output: PRINTED,
            named: vec![named("qps", Some(1000.0), None)],
            want: (
                outcome(Verdict::Failed, "qps is 950 req/s, below its min 1000", Some(0)),
                vec![number("qps", 950.0, "req/s")],
            ),
        },
        Row {
            label: "missing",
            given: proven(),
            output: PRINTED,
            named: vec![named("absent", None, None), named("qps", None, Some(1.0)), named("gone", None, None)],
            want: (
                outcome(Verdict::Broken, "the run printed no absent, gone", Some(0)),
                vec![number("qps", 950.0, "req/s")],
            ),
        },
        Row {
            label: "not a number",
            given: proven(),
            output: "speed=fast km/h\nrate=inf /s\n",
            named: vec![named("rate", None, None), named("speed", None, None)],
            want: (outcome(Verdict::Broken, "rate printed inf, which is not a number", Some(0)), vec![]),
        },
        Row {
            label: "a nonzero exit stays failed",
            given: outcome(Verdict::Failed, "", Some(1)),
            output: PRINTED,
            named: vec![named("depth", None, None)],
            want: (outcome(Verdict::Failed, "", Some(1)), vec![number("depth", 3.0, "")]),
        },
        Row {
            label: "a broken run stays broken",
            given: outcome(Verdict::Broken, "warning: registry down", Some(0)),
            output: PRINTED,
            named: vec![named("absent", None, None), named("p50_ms", None, Some(1.0))],
            want: (outcome(Verdict::Broken, "warning: registry down", Some(0)), vec![number("p50_ms", 12.5, "ms")]),
        },
        Row {
            label: "a run whose tool is not available stays not available",
            given: outcome(Verdict::NotAvailable, "jin-no-such-tool", Some(127)),
            output: "sh: jin-no-such-tool: command not found\n",
            named: vec![named("qps", None, None)],
            want: (outcome(Verdict::NotAvailable, "jin-no-such-tool", Some(127)), vec![]),
        },
    ];
    let wrong: Vec<String> = rows
        .into_iter()
        .filter_map(|row| {
            let got = measure_outcome(row.given, &RunLog::text(row.output), &row.named);
            (got != row.want).then(|| format!("{}: got {got:?}, want {:?}", row.label, row.want))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
