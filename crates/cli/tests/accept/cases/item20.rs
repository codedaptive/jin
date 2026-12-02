//! Item 20: a JUnit results file left by an earlier run, with a command that now writes none, is `broken`; a run that
//! writes the same results as before is read normally.
use crate::support::{ccjin, new_repo, receipt_files, run_case, write_file};

/// The junit runner reads out/results.xml, which the command copies from the fixture.
#[cfg(not(windows))]
const COPYING: &str = r#"[[check]]
id = "j"
runner = "junit"
results = "out/results.xml"
run = ["sh", "-c", "mkdir -p out && cp fixtures/pass.xml out/results.xml"]
"#;

/// Windows' form, with PowerShell for sh; a failed copy exits 1.
#[cfg(windows)]
const COPYING: &str = r#"[[check]]
id = "j"
runner = "junit"
results = "out/results.xml"
run = ["powershell", "-NoProfile", "-Command", "New-Item -ItemType Directory -Force out | Out-Null; Copy-Item fixtures/pass.xml out/results.xml"]
"#;

/// The same check with a command that writes no results.
#[cfg(not(windows))]
const WRITES_NONE: &str = r#"[[check]]
id = "j"
runner = "junit"
results = "out/results.xml"
run = ["sh", "-c", "true"]
"#;

/// Windows' form, with PowerShell for sh.
#[cfg(windows)]
const WRITES_NONE: &str = r#"[[check]]
id = "j"
runner = "junit"
results = "out/results.xml"
run = ["powershell", "-NoProfile", "-Command", "exit 0"]
"#;

/// One suite of one passing test case.
const PASS_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<testsuites tests="1" failures="0" errors="0">
  <testsuite name="accept" tests="1" failures="0" errors="0" skipped="0">
    <testcase classname="accept" name="t_junit_pass" time="0.001"/>
  </testsuite>
</testsuites>
"#;

/// new_repo makes a cargo package, which needs a target; the junit check does not use it.
const LIB: &str = "pub fn one() -> u32 {\n    1\n}\n";

#[test]
#[ignore = "acceptance: make accept"]
fn item_20_a_stale_results_file_is_broken() {
    run_case(20, |w, c| {
        let files = [("jin.toml", COPYING), ("fixtures/pass.xml", PASS_XML), ("src/lib.rs", LIB)];
        let repo = new_repo(w, "twenty", &files);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(
            ran.code == Some(0) && ran.stdout.split_whitespace().any(|w| w == "proven"),
            &format!("ccjin run of the copying check exits 0, proven, saw {}", ran.shown()),
        );

        // The results file an earlier run left, written here so it is there whatever the first run did.
        write_file(&repo, "out/results.xml", PASS_XML);
        write_file(&repo, "jin.toml", WRITES_NONE);
        let ran = ccjin(w, &repo, &["run"]);
        c.check(
            ran.code == Some(5) && ran.stdout.contains("broken"),
            &format!("ccjin run with a command that writes no results exits 5, broken, saw {}", ran.shown()),
        );
        let receipts = receipt_files(&repo, "j");
        c.check(receipts.len() == 1, &format!("one receipt in validation/jin/j, saw {receipts:?}"));

        write_file(&repo, "jin.toml", COPYING);
        let ran = ccjin(w, &repo, &["run", "--fresh"]);
        c.check(
            ran.code == Some(0) && ran.stdout.split_whitespace().any(|w| w == "proven"),
            &format!("ccjin run --fresh writing the same results again exits 0, proven, saw {}", ran.shown()),
        );
    });
}
