use super::libtest_section::LibtestSection;
use crate::TestOutcome::{Failed, Passed, Skipped};

#[test]
fn reads_lines_without_closing_waiting_names_at_summaries() {
    let rows = [
        (
            "a copy inside the parent's stretch",
            "running 2 tests\ntest a ... \nrunning 1 test\ntest c ... \nok\ntest result: ok. 1 passed; 0 failed;\n\
             test b ... ok\nok\ntest result: ok. 2 passed; 0 failed;",
            vec![("b", Passed, (6, 0)), ("a", Passed, (1, 0))],
            Some((2, 0)), (2, 0), vec![], vec![],
        ),
        (
            "two copies open at once",
            "running 1 test\nrunning 1 test\nrunning 1 test\ntest x ... \ntest y ... \ntest a ... \n\
             failures:\n    x\n\ntest result: FAILED. 0 passed; 1 failed;\nignored\n\
             test result: ok. 1 passed; 0 failed;\ntest result: ok. 1 passed; 0 failed;",
            vec![], Some((1, 0)), (0, 0), vec![], vec![("a", (5, 0))],
        ),
        (
            "one waiting across a summary",
            "test a ... test b ... ok\ntest result: ok. 1 passed; 0 failed;\nFAILED\nfailures:\n    a\n\n\
             test result: FAILED. 0 passed; 1 failed;",
            vec![("b", Passed, (0, 1)), ("a", Failed, (0, 0))],
            Some((1, 1)), (1, 1), vec!["a"], vec![],
        ),
        (
            "ambiguous statuses and an ignored test",
            "test a ... \ntest b ... \ntest c ... ignored\nok\nok\ntest result: ok. 2 passed; 0 failed;",
            vec![("c", Skipped, (2, 0))],
            Some((2, 0)), (0, 0), vec![], vec![("a", (0, 0)), ("b", (1, 0))],
        ),
        ("no counts", "test x ... ok", vec![("x", Passed, (0, 0))], None, (1, 0), vec![], vec![]),
    ];
    for (label, log, results, summary, read, listed, waiting) in rows {
        let mut section = LibtestSection::default();
        let got: Vec<_> = log.lines().enumerate().filter_map(|(at, line)| section.read(line, at)).collect();
        let got: Vec<_> = got.iter().map(|(name, outcome, seen)| (name.as_str(), *outcome, *seen)).collect();
        assert_eq!(got, results, "{label}");
        assert_eq!(section.summary, summary, "{label}");
        assert_eq!(section.read, read, "{label}");
        assert_eq!(section.listed, listed, "{label}");
        let left: Vec<_> = section.waiting.iter().map(|(name, seen)| (name.as_str(), *seen)).collect();
        assert_eq!(left, waiting, "{label}");
    }
}
