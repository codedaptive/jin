use super::json_entries_tests::TABLE_JSON;
use super::plain_entries_tests::TABLE_V;
use super::read_times::read_times;
use crate::text::RunLog;
use crate::TestTime;

const TIMED_V: &str = concat!(
    "=== RUN   TestSlow\n",
    "--- PASS: TestSlow (1.25s)\n",
    "=== RUN   TestOdd\n",
    "--- PASS: TestOdd (later)\n",
    "=== RUN   TestNested\n",
    "=== RUN   TestNested/deep_(one)\n",
    "--- FAIL: TestNested (2.50s)\n",
    "    --- FAIL: TestNested/deep_(one) (2.40s)\n",
    "FAIL\n",
    "FAIL\texample.com/m/slow\t3.010s\n",
);

fn time(name: &str, seconds: f64) -> TestTime {
    TestTime { name: name.to_string(), seconds }
}

#[test]
fn read_times_gives_each_plain_result_lines_seconds() {
    let rows: [(&str, &str, Vec<TestTime>); 3] = [
        (
            "go test -v: a pass, a failure, a skip and subtests",
            TABLE_V,
            vec![
                time("TestPass", 0.0),
                time("TestFail", 0.0),
                time("TestSkip", 0.0),
                time("TestTable", 0.0),
                time("TestTable/case_1", 0.0),
                time("TestTable/case_2", 0.0),
            ],
        ),
        (
            "seconds read, a bracket that does not parse skipped",
            TIMED_V,
            vec![time("TestSlow", 1.25), time("TestNested", 2.5), time("TestNested/deep_(one)", 2.4)],
        ),
        ("go test -json gives none", TABLE_JSON, vec![]),
    ];
    for (case, log, expected) in rows {
        assert_eq!(read_times(&RunLog::text(log)), expected, "{case}");
    }
}
