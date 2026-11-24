use super::support::{check, TempDir};
use checks::{Kind, MeasureNumber};
use receipts::Verdict;
use runners::{measure::run_measure_and_versions, RunOptions, Watch};
use std::collections::BTreeMap;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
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
fn run_measure_and_versions_gives_the_versions_of_the_run() {
    for (label, missing) in [("ran", false), ("never starts", true)] {
        let dir = TempDir::new();
        for (tool, version) in [("cargo", "cargo 1.99.0 (shim)"), ("rustc", "rustc 1.99.0 (shim)")] {
            let shim = dir.outside(tool);
            let cwds = dir.outside("cwds").to_str().unwrap().replace('\'', "'\\''");
            fs::write(&shim, format!("#!/bin/sh\npwd -P >> '{cwds}'\nprintf '%s\\n' '{version}'\n")).unwrap();
            fs::set_permissions(&shim, fs::Permissions::from_mode(0o755)).unwrap();
        }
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
            check.tools = vec!["tensile-no-such-tool".into()];
        } else {
            fs::write(&probe, "#!/bin/sh\n[ \"$COREPACK_ENABLE_NETWORK\" = 0 ] || exit 1\nprintf 'probe-tool 2.5.0\\n'\n").unwrap();
            fs::set_permissions(&probe, fs::Permissions::from_mode(0o755)).unwrap();
            check.tools = vec![probe.to_str().unwrap().to_owned()];
        }
        let watch = Watch {
            hang_window: Watch::default().hang_window,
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
            assert!(result.run.outcome.reason.contains("tensile-no-such-tool"), "{label}: {}", result.run.outcome.reason);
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
            let repo = fs::canonicalize(dir.path("")).unwrap();
            let scratch = fs::canonicalize(dir.outside("scratch")).unwrap();
            for cwd in lines {
                let cwd = Path::new(cwd);
                assert!(cwd.starts_with(&scratch) && !cwd.starts_with(&repo), "{label}: {cwd:?}");
            }
        }
    }
}
