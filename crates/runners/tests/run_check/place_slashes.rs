use super::support::{check, script, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::TestOutcome;

#[test]
fn place_slashes_follow_the_platform_without_changing_the_message() {
    let dir = TempDir::new();
    script(
        &dir.path("check.sh"),
        r"cat <<'LOG'
running 1 test
test tests::subtracts ... FAILED

failures:

---- tests::subtracts stdout ----
thread 'tests::subtracts' panicked at src\lib.rs:5:9:
cannot open C:\tmp\x

failures:
    tests::subtracts

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
LOG
exit 101
",
        &r"echo running 1 test
echo test tests::subtracts ... FAILED
echo.
echo failures:
echo.
echo ---- tests::subtracts stdout ----
echo thread 'tests::subtracts' panicked at src\lib.rs:5:9:
echo cannot open C:\tmp\x
echo.
echo failures:
echo     tests::subtracts
echo.
echo test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s
exit /b 101
"
        .replace('\n', "\r\n"),
    );
    let run: &[&str] = if cfg!(windows) { &["cmd", "/C", "check.sh.cmd"] } else { &["sh", "check.sh"] };
    let result = dir.run(&check(Kind::Test, Some("cargo"), run));
    assert_eq!(result.outcome.verdict, Verdict::Failed);
    assert_eq!(result.entries.len(), 1);
    let entry = &result.entries[0];
    assert_eq!(entry.name, "tests::subtracts");
    assert_eq!(entry.outcome, TestOutcome::Failed);
    let expected = if cfg!(windows) { "src/lib.rs:5:9" } else { r"src\lib.rs:5:9" };
    assert_eq!(entry.place.as_deref(), Some(expected));
    assert_eq!(entry.message.as_deref(), Some(r"cannot open C:\tmp\x"));
}
