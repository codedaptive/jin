// codechi:test zut
use crate::told_repeat::told_repeat;
use cjin_report::Report;

#[test]
fn a_told_exit_5_line_says_repeat_once_at_its_end() {
    let saved = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved.";
    let repeat = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command.";
    let bound = "the bound passed; tests left: py:t (1). What finished is saved.";
    for (row, exit, stop_line, expected) in [
        ("exit 5, told line", 5, Some(saved), Some(repeat)),
        ("exit 5, already said", 5, Some(repeat), Some(repeat)),
        ("exit 5, bound line", 5, Some(bound), Some(bound)),
        ("exit 1, told line", 1, Some(saved), Some(saved)),
        ("exit 4, told line", 4, Some(saved), Some(saved)),
        ("exit 5, no stop line", 5, None, None),
    ] {
        let mut report = Report { exit, stop_line: stop_line.map(str::to_owned), ..Report::default() };
        told_repeat(&mut report);
        assert_eq!(report.stop_line.as_deref(), expected, "{row}");
        assert_eq!(report.exit, exit, "{row}");
    }
}
