use super::result_line::result_line;
use crate::TestOutcome::{self, Failed, Passed, Skipped};

type Read<'a> = Option<(&'a str, TestOutcome, &'a str)>;

#[test]
fn result_line_gives_name_outcome_and_bracket() {
    let rows: [(&str, &str, Read<'_>); 7] = [
        ("a pass", "--- PASS: TestPass (0.00s)", Some(("TestPass", Passed, "0.00s"))),
        ("a failure", "--- FAIL: TestFail (1.25s)", Some(("TestFail", Failed, "1.25s"))),
        ("a skip", "--- SKIP: TestSkip (0.00s)", Some(("TestSkip", Skipped, "0.00s"))),
        ("an indented subtest", "    --- PASS: TestTable/case_1 (0.01s)", Some(("TestTable/case_1", Passed, "0.01s"))),
        ("a name holding ` (`", "--- PASS: TestA/x_(y) (0.00s)", Some(("TestA/x_(y)", Passed, "0.00s"))),
        ("no closing bracket", "--- PASS: TestPass (0.00s", None),
        ("another word", "--- BENCH: TestPass (0.00s)", None),
    ];
    for (case, line, expected) in rows {
        assert_eq!(result_line(line), expected, "{case}");
    }
}
