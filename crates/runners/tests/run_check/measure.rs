use super::support::{check, TempDir};
use checks::{Kind, MeasureNumber};
use receipts::Verdict;
use runners::{measure::run_measure, RunOptions, Watch};
use std::time::Duration;

/// A named number with its limits: name, min, max.
type Named<'a> = (&'a str, Option<f64>, Option<f64>);

/// One case: its label, the numbers it names, the verdict and the parts its reason must hold.
type Row<'a> = (&'a str, &'a [Named<'a>], Verdict, &'a [&'a str]);

#[test]
fn measure_reports_named_numbers_and_verdicts() {
    let rows: &[Row] = &[
        ("within limits", &[("qps", Some(900.0), None), ("p50_ms", None, Some(15.0))], Verdict::Proven, &[]),
        ("above maximum", &[("p50_ms", None, Some(10.0))], Verdict::Failed, &["p50_ms", "12.5", "10"]),
        ("below minimum", &[("qps", Some(1000.0), None)], Verdict::Failed, &["qps", "950", "1000"]),
        ("missing", &[("absent", None, None)], Verdict::Broken, &["absent"]),
    ];

    for (label, named, verdict, reason_parts) in rows {
        let dir = TempDir::new();
        let check = check(Kind::Measure, None, &[
            "sh", "-c", "printf 'p50_ms=12.5 ms\nqps=950 req/s\nextra=42 widgets\nnoise line\n'",
        ]);
        let numbers: Vec<MeasureNumber> = named.iter().map(|(name, min, max)| MeasureNumber {
            name: (*name).into(), min: *min, max: *max,
        }).collect();
        let watch = Watch {
            hang_window: Watch::default().hang_window,
            tick: Duration::from_millis(100),
            kill_grace: Duration::from_secs(1),
            alive_every: None,
        };
        let result = run_measure(
            &check, &numbers, &dir.path(""), &dir.outside("output.log"),
            &dir.outside("scratch"), &watch, &RunOptions::default(),
        );
        assert_eq!(&result.run.outcome.verdict, verdict, "{label}: {}", result.run.outcome.reason);
        assert_eq!(result.run.outcome.exit_code, Some(0), "{label}");
        for part in *reason_parts {
            assert!(result.run.outcome.reason.contains(part), "{label}: {}", result.run.outcome.reason);
        }
        if *label == "within limits" {
            assert_eq!(result.numbers.len(), 2, "{label}");
            assert_eq!(result.numbers[0].name, "qps");
            assert_eq!(result.numbers[0].value, 950.0);
            assert_eq!(result.numbers[0].unit, "req/s");
            assert_eq!(result.numbers[1].name, "p50_ms");
            assert_eq!(result.numbers[1].value, 12.5);
            assert_eq!(result.numbers[1].unit, "ms");
        }
    }
}
