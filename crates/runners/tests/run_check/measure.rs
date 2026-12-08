use super::support::{check, cwd_shims, folder_forms, script, shell, TempDir};
use checks::{Kind, MeasureNumber};
use receipts::Verdict;
use runners::{measure::run_measure_and_versions, RunOptions, Watch};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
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
        let check = check(Kind::Measure, None, &shell(
            "printf 'p50_ms=12.5 ms\nqps=950 req/s\nextra=42 widgets\nnoise line\n'",
            "echo p50_ms=12.5 ms& echo qps=950 req/s& echo extra=42 widgets& echo noise line",
        ));
        let numbers: Vec<MeasureNumber> = named.iter().map(|(name, min, max)| MeasureNumber {
            name: (*name).into(), min: *min, max: *max,
        }).collect();
        let watch = Watch {
            tick: Duration::from_millis(100),
            kill_grace: Duration::from_secs(1),
            alive_every: None,
            pass_through: false,
        };
        let result = run_measure_and_versions(
            &check, &numbers, &dir.path(""), &dir.outside("output.log"),
            &dir.outside("scratch"), &watch, &RunOptions::default(),
        ).0;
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

#[test]
fn measure_never_counts_tests() {
    let rows = [
        ("no runner", None, "printf 'p50_ms=12.5 ms\n'", "echo p50_ms=12.5 ms"),
        (
            "cargo runner, libtest lines", Some("cargo"),
            "printf '%s\n' 'running 2 tests' 'test adds ... ok' 'test subtracts ... FAILED' 'test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s' 'p50_ms=12.5 ms'",
            "echo running 2 tests & echo test adds ... ok & echo test subtracts ... FAILED & echo test result: FAILED. 1 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s & echo p50_ms=12.5 ms",
        ),
    ];
    let mut failures = Vec::new();
    for (label, runner, unix, windows) in rows {
        let row = std::panic::catch_unwind(|| {
            let dir = TempDir::new();
            let check = check(Kind::Measure, runner, &shell(unix, windows));
            let numbers = [MeasureNumber { name: "p50_ms".into(), min: None, max: None }];
            let watch = Watch {
                tick: Duration::from_millis(100),
                kill_grace: Duration::from_secs(1),
                alive_every: None,
                pass_through: false,
            };
            let result = run_measure_and_versions(
                &check, &numbers, &dir.path(""), &dir.outside("output.log"),
                &dir.outside("scratch"), &watch, &RunOptions::default(),
            ).0;
            assert_eq!(result.run.outcome.verdict, Verdict::Proven, "{label}: {}", result.run.outcome.reason);
            assert!(result.run.entries.is_empty(), "{label}: entries: {:?}", result.run.entries);
            assert!(!result.run.tests_not_counted, "{label}: tests_not_counted");
        });
        if row.is_err() {
            failures.push(label);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn run_measure_and_versions_gives_the_versions_of_the_run() {
    for (label, missing) in [("ran", false), ("never starts", true)] {
        let dir = TempDir::new();
        cwd_shims(&dir);
        fs::write(dir.path("README"), "tracked\n").unwrap();
        for args in [&["add", "."][..], &["commit", "-qm", "initial"][..]] {
            let output = Command::new("git")
                .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                .args(args).current_dir(dir.path("")).output().unwrap();
            assert!(output.status.success(), "{label}: git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
        }
        let cargo = dir.outside("cargo");
        let mut check = check(Kind::Test, Some("cargo"), &[cargo.to_str().unwrap(), "--version"]);
        check.env.insert("RUSTC".into(), dir.outside("rustc").to_str().unwrap().into());
        let probe = dir.outside("probe-tool");
        if missing {
            check.tools = vec!["jin-no-such-tool".into()];
        } else {
            script(
                &probe,
                "[ \"$COREPACK_ENABLE_NETWORK\" = 0 ] || exit 1\nprintf 'probe-tool 2.5.0\\n'\n",
                "if not \"%COREPACK_ENABLE_NETWORK%\"==\"0\" exit /b 1\r\necho probe-tool 2.5.0\r\n",
            );
            check.tools = vec![probe.to_str().unwrap().to_owned()];
        }
        let watch = Watch {
            tick: Duration::from_millis(100),
            kill_grace: Duration::from_secs(1),
            alive_every: None,
            pass_through: false,
        };
        let (result, versions) = run_measure_and_versions(
            &check, &[], &dir.path(""), &dir.outside("output.log"), &dir.outside("scratch"), &watch,
            &RunOptions { sealed: true, ..RunOptions::default() },
        );
        if missing {
            assert_eq!(result.run.outcome.verdict, Verdict::NotAvailable, "{label}");
            assert!(result.run.outcome.reason.contains("jin-no-such-tool"), "{label}: {}", result.run.outcome.reason);
            assert!(result.run.report.is_none(), "{label}");
            assert!(versions.is_empty(), "{label}: {versions:?}");
        } else {
            assert_ne!(result.run.outcome.verdict, Verdict::NotAvailable, "{label}");
            assert!(result.run.report.is_some(), "{label}");
            assert_eq!(versions, BTreeMap::from([
                ("cargo".to_owned(), "1.99.0".to_owned()),
                ("rustc".to_owned(), "1.99.0".to_owned()),
                (probe.to_str().unwrap().to_owned(), "2.5.0".to_owned()),
            ]), "{label}");
            let cwds = fs::read_to_string(dir.outside("cwds")).unwrap();
            let lines: Vec<_> = cwds.lines().collect();
            assert!(lines.len() >= 2, "{label}: expected probe cwd records: {cwds:?}");
            let repo = folder_forms(&dir.path(""));
            let scratch = folder_forms(&dir.outside("scratch"));
            for cwd in lines {
                let cwd = Path::new(cwd);
                let under = |forms: &[PathBuf]| forms.iter().any(|form| cwd.starts_with(form));
                assert!(under(&scratch) && !under(&repo), "{label}: {cwd:?}");
            }
        }
    }
}
