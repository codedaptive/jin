use std::collections::BTreeMap;

use receipts::{FailingTest, Number, Receipt};
use serde_json::json;

use super::show_fixture::show_fixture;
use super::show_plain;

/// One row: its name, the receipt, its shared folder, its numbers, the expected text.
type Row<'a> = (&'a str, Receipt, Option<&'a str>, &'a [Number], &'a str);

#[test]
fn show_plain_writes_each_fact_on_its_labelled_line() {
    let mut not_clean = show_fixture(true);
    not_clean.code.clean = Some(false);
    not_clean.code.after = "c0de".into();
    not_clean.code.sealed = false;
    let mut legacy = show_fixture(true);
    legacy.check.id = "Unit".into();
    let mut flaky = show_fixture(true);
    flaky.flaky = vec![
        FailingTest { name: "t_flap".into(), place: "search/f.rs:3".into(), message: "timed out".into() },
        FailingTest { name: "t_blink".into(), place: "search/g.rs:8".into(), message: String::new() },
    ];
    let mut measure = show_fixture(true);
    measure.check.kind = "measure".into();
    measure.tests.missing = vec!["t_old".into()];
    let numbers = vec![
        Number { name: "speed".into(), value: 100.0, unit: "ops".into() },
        Number { name: "size".into(), value: 2.0, unit: String::new() },
    ];
    let mut takes_in = show_fixture(true);
    takes_in.check.definition =
        json!({"run": "cargo test", "runner": "cargo", "also": ["../lab/", "../shared/"], "starts": "scripts/run.sh"});
    takes_in.code.files =
        BTreeMap::from([("Cargo.lock".to_owned(), "d1".to_owned()), ("src/lib.rs".to_owned(), "d2".to_owned())]);
    let rows: Vec<Row> = vec![
        (
            "shared failed receipt",
            show_fixture(false),
            Some("validation/jin/search-unit"),
            &[],
            concat!(
                "receipt  8b21d04c7e11a3f2  in validation/jin/search-unit/\n",
                "check    search-unit  test  level unit\n",
                "verdict  failed: 2 tests failed  exit code 101\n",
                "code     c0de  commit abc123  clean  not sealed\n",
                "covers   declared: search/, Cargo.lock\n",
                "command  cargo test\n",
                "platform macos-arm64  machine m-1a2b\n",
                "tools    cargo 1.80.0, rustc 1.80.0\n",
                "tests    86 passed, 2 failed, 0 skipped\n",
                "  search/tests/test_filters.py:57  test_date_range_is_inclusive\n",
                "    assert 3 == 4\n",
                "  search/lib.rs:9  t_quiet\n",
                "gone     t_old, t_older\n",
                "log      5120 characters\n",
            ),
        ),
        (
            "shared in the legacy folder named by the raw id",
            legacy,
            Some("validation/jin/Unit"),
            &[],
            concat!(
                "receipt  0123456789abcdef  in validation/jin/Unit/\n",
                "check    Unit  test\n",
                "verdict  proven\n",
                "code     c0de  commit none  clean unknown  sealed  changed during the run\n",
                "covers   whole\n",
                "platform macos-arm64  machine m-1a2b\n",
                "tools    none\n",
                "tests    3 passed, 0 failed, 1 skipped\n",
                "log      0 characters\n",
            ),
        ),
        (
            "store-only proven receipt, code moved",
            show_fixture(true),
            None,
            &[],
            concat!(
                "receipt  0123456789abcdef  in this machine's store only\n",
                "check    search-unit  test\n",
                "verdict  proven\n",
                "code     c0de  commit none  clean unknown  sealed  changed during the run\n",
                "covers   whole\n",
                "platform macos-arm64  machine m-1a2b\n",
                "tools    none\n",
                "tests    3 passed, 0 failed, 1 skipped\n",
                "log      0 characters\n",
            ),
        ),
        (
            "not clean, not sealed, code unmoved",
            not_clean,
            None,
            &[],
            concat!(
                "receipt  0123456789abcdef  in this machine's store only\n",
                "check    search-unit  test\n",
                "verdict  proven\n",
                "code     c0de  commit none  not clean  not sealed\n",
                "covers   whole\n",
                "platform macos-arm64  machine m-1a2b\n",
                "tools    none\n",
                "tests    3 passed, 0 failed, 1 skipped\n",
                "log      0 characters\n",
            ),
        ),
        (
            "proven receipt with two flaky tests, one without a message",
            flaky,
            None,
            &[],
            concat!(
                "receipt  0123456789abcdef  in this machine's store only\n",
                "check    search-unit  test\n",
                "verdict  proven\n",
                "code     c0de  commit none  clean unknown  sealed  changed during the run\n",
                "covers   whole\n",
                "platform macos-arm64  machine m-1a2b\n",
                "tools    none\n",
                "tests    3 passed, 0 failed, 1 skipped\n",
                "flaky    search/f.rs:3  t_flap\n",
                "    timed out\n",
                "flaky    search/g.rs:8  t_blink\n",
                "log      0 characters\n",
            ),
        ),
        (
            "measure receipt with its numbers after the gone line, before the log",
            measure,
            None,
            &numbers,
            concat!(
                "receipt  0123456789abcdef  in this machine's store only\n",
                "check    search-unit  measure\n",
                "verdict  proven\n",
                "code     c0de  commit none  clean unknown  sealed  changed during the run\n",
                "covers   whole\n",
                "platform macos-arm64  machine m-1a2b\n",
                "tools    none\n",
                "gone     t_old\n",
                "numbers  speed=100 ops, size=2\n",
                "log      0 characters\n",
            ),
        ),
        (
            "also, starts and pins after covers",
            takes_in,
            None,
            &[],
            concat!(
                "receipt  0123456789abcdef  in this machine's store only\n",
                "check    search-unit  test\n",
                "verdict  proven\n",
                "code     c0de  commit none  clean unknown  sealed  changed during the run\n",
                "covers   whole\n",
                "also     ../lab/, ../shared/\n",
                "starts   scripts/run.sh\n",
                "pins     Cargo.lock\n",
                "platform macos-arm64  machine m-1a2b\n",
                "tools    none\n",
                "tests    3 passed, 0 failed, 1 skipped\n",
                "log      0 characters\n",
            ),
        ),
    ];
    for (name, receipt, folder, numbers, expected) in rows {
        assert_eq!(show_plain(&receipt, folder, numbers), expected, "row: {name}");
    }
    let mut command = show_fixture(true);
    command.check.kind = "command".into();
    command.tests.passed = 0;
    command.tests.skipped = 0;
    let output = show_plain(&command, None, &[]);
    assert_eq!(output.lines().find(|line| line.starts_with("tests ")), Some("tests    not counted"), "command");
}
