use super::with_log_lines::with_log_lines;
use crate::report::{CheckReport, FailingTest, Verdict};
use receipts::Receipt;
use receipts::Verdict::{Failed, Proven};
use std::cell::RefCell;

#[test]
fn with_log_lines_reads_only_local_failed_logs() {
    let show = Some("ccjin show 5c0e7a91d2b34f68 --log");
    let missing = Some(
        "the log of receipt 5c0e7a91d2b34f68 is not on this machine: a log stays in the store of the machine that ran the check",
    );
    let unreadable = Some("the log of receipt 5c0e7a91d2b34f68 cannot be read: denied");
    let read: &[&str] = &["5c0e7a91d2b34f68"];
    let failed = CheckReport { id: "lint".into(), verdict: Verdict::Receipt(Failed), ..CheckReport::default() };
    let named = CheckReport {
        failures: vec![FailingTest { name: "unit".into(), ..FailingTest::default() }],
        ..failed.clone()
    };
    let proven = CheckReport { verdict: Verdict::Receipt(Proven), ..failed.clone() };
    let output = Ok(Some("error\n\nexit 1\n"));
    let rows = [
        ("local", &failed, "here", output, show, Some(vec!["error".into(), "exit 1".into()]), read),
        ("empty", &failed, "here", Ok(Some("")), show, Some(vec![]), read),
        ("blank", &failed, "here", Ok(Some(" \n\t\n")), show, Some(vec![]), read),
        ("named", &named, "here", output, show, None, read),
        ("remote", &failed, "away", output, missing, None, &[]),
        ("gone", &failed, "here", Ok(None), missing, None, read),
        ("unreadable", &failed, "here", Err("denied"), unreadable, None, read),
        ("pass", &proven, "here", output, None, None, &[]),
    ];
    for (name, report, machine, available, whole, tail, ids) in rows {
        let receipt = Receipt { id: "5c0e7a91d2b34f68".into(), machine: machine.into(), ..Receipt::default() };
        let asked = RefCell::new(Vec::<String>::new());
        let log = |id: &str| {
            asked.borrow_mut().push(id.into());
            available.map(|text| text.map(|s| s.as_bytes().to_vec())).map_err(std::io::Error::other)
        };
        let expected = CheckReport {
            whole_output: whole.map(Into::into),
            log_tail: tail,
            ..report.clone()
        };
        assert_eq!(with_log_lines(report.clone(), &receipt, "here", &log), expected, "{name}");
        assert_eq!(asked.into_inner(), ids, "{name}: ids asked");
    }
}
