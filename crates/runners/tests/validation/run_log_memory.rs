use super::peak_during::peak_during;
use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::TestOutcome;
use std::fs;
use std::process::Command;

#[test]
fn run_log_memory() {
    let rows = [
        ("cargo", r#"awk 'BEGIN {
            noise = sprintf("%0420d", 0)
            for (i = 1; i <= 500000; i++) {
                print noise
                if (i % 100 == 0) {
                    n = i / 100
                    printf "test m::t_%d ... %s\n", n, (n <= 10 ? "FAILED" : "ok")
                }
            }
            print "test result: FAILED. 4990 passed; 10 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.00s"
        }'; exit 101"#),
        ("go", r#"awk 'BEGIN {
            noise = sprintf("%0420d", 0)
            for (i = 1; i <= 500000; i++) {
                n = int((i - 1) / 100) + 1
                printf "{\"Action\":\"output\",\"Package\":\"p\",\"Test\":\"Test%d\",\"Output\":\"%s\\n\"}\n", n, noise
                if (i % 100 == 0)
                    printf "{\"Action\":\"%s\",\"Package\":\"p\",\"Test\":\"Test%d\",\"Elapsed\":0}\n", (n <= 10 ? "fail" : "pass"), n
            }
        }'; exit 1"#),
        ("pytest", r#"awk 'BEGIN {
            noise = sprintf("%0420d", 0)
            for (i = 1; i <= 500000; i++) {
                print noise
                if (i % 100 == 0) {
                    n = i / 100
                    printf "test_x.py::test_%d %s\n", n, (n <= 10 ? "FAILED" : "PASSED")
                }
            }
            print "==== 10 failed, 4990 passed in 1.00s ===="
        }'; exit 1"#),
        ("junit", r#"awk 'BEGIN {
            file = "results.xml"
            print "<testsuites><testsuite>" > file
            for (i = 1; i <= 5000; i++) {
                if (i <= 10)
                    printf "<testcase classname=\"c\" name=\"t%d\"><failure message=\"x\"/></testcase>\n", i > file
                else
                    printf "<testcase classname=\"c\" name=\"t%d\"/>\n", i > file
            }
            print "</testsuite></testsuites>" > file
            close(file)
            noise = sprintf("%0420d", 0)
            for (i = 1; i <= 500000; i++) print noise
        }'; exit 1"#),
    ];
    let mut results = Vec::new();
    for (name, command) in rows {
        let dir = TempDir::new();
        fs::write(dir.path(".gitignore"), "results.xml\n").unwrap();
        for args in [
            vec!["add", "."],
            vec!["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"],
        ] {
            assert!(Command::new("git").args(args).current_dir(dir.path("")).status().unwrap().success());
        }
        let mut check = check(Kind::Test, Some(name), &["sh", "-c", command]);
        if name == "junit" {
            check.results = Some("results.xml".into());
        }
        let (run, peak) = peak_during(|| dir.run(&check));
        eprintln!("{name}: peak {:.2} MiB ({peak} bytes)", peak as f64 / (1024.0 * 1024.0));
        let bytes = fs::metadata(dir.outside("output.log")).map(|metadata| metadata.len()).unwrap_or(0);
        results.push((name, peak, bytes, run));
    }

    for (name, _, bytes, run) in &results {
        assert!(*bytes >= 200 * 1024 * 1024, "{name}: log was {bytes} bytes");
        assert_eq!(run.entries.len(), 5000, "{name}: {}", run.outcome.reason);
        assert_eq!(run.entries.iter().filter(|entry| entry.outcome == TestOutcome::Failed).count(), 10, "{name}");
        assert_eq!(run.outcome.verdict, Verdict::Failed, "{name}: {}", run.outcome.reason);
    }
    // The threshold is Orc-Jin #6050's: a run holds under 50 MiB, whatever its log's size.
    for (name, peak, _, _) in &results {
        assert!(*peak < 50 * 1024 * 1024, "{name}: peak {peak} bytes exceeds 50 MiB");
    }
}
