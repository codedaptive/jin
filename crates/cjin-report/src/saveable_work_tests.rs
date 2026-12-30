// codechi:test zut
use crate::ran_line_tests::row;
use crate::{Ran, Report};
use cjin_rows::Row;

fn ran(result_id: &str, reads: Vec<Row>) -> Ran {
    Ran { result_id: result_id.into(), reads, ..row("pass") }
}

#[test]
fn saveable_work_says_whether_a_save_or_a_receipt_has_anything_to_keep() {
    let isolation = |candidate| Row::isolation("tests/a.py", &Default::default(), candidate);
    let staged = |id, reads| Ran { staged_run: Some("pending".into()), ..ran(id, reads) };
    let file = || Row::new(cjin_rows::WT, "tests/a.py", "h");
    let learn = || (row("pass").case, vec![]);
    for (label, receipt_to_write, saved_runs, runs, pending, expected) in [
        ("nothing finished", false, 0, vec![], vec![], false),
        ("a receipt to write with no run", true, 0, vec![], vec![], true),
        ("a run with a result", false, 0, vec![ran("r1", vec![])], vec![], true),
        ("a provisional result", false, 0, vec![staged("r1", vec![])], vec![], false),
        ("a staged isolation read", false, 0, vec![staged("", vec![isolation(false)])], vec![], false),
        ("a settled result beside a staged one", false, 0, vec![staged("r1", vec![]), ran("r2", vec![])], vec![], true),
        ("an isolation read and no result", false, 0, vec![ran("", vec![isolation(false)])], vec![], true),
        ("a candidate read and no result", false, 0, vec![ran("", vec![isolation(true)])], vec![], true),
        ("only an untracked run", false, 0, vec![ran("", vec![file()])], vec![], false),
        ("an untracked run beside a kept one", false, 0, vec![ran("", vec![file()]), ran("r1", vec![])], vec![], true),
        ("only saved runs", false, 2, vec![ran("r1", vec![]), ran("", vec![isolation(false)])], vec![], false),
        ("a kept run after the saved one", false, 1, vec![ran("r1", vec![]), ran("r2", vec![])], vec![], true),
        ("an isolation read after the saved run", false, 1, vec![ran("r1", vec![]), ran("", vec![isolation(false)])], vec![], true),
        ("an untracked run after the saved one", false, 1, vec![ran("r1", vec![]), ran("", vec![file()])], vec![], false),
        ("a receipt to write after the saved run", true, 1, vec![ran("r1", vec![])], vec![], true),
        ("a learn adds pending and no ran", false, 0, vec![], vec![learn()], false),
        ("a learn after the saved run adds pending and no ran", false, 1, vec![ran("r1", vec![])], vec![learn()], false),
    ] {
        let report = Report { receipt_to_write, saved_runs, ran: runs, pending, ..Report::default() };
        assert_eq!(report.saveable_work(), expected, "{label}");
    }
}
