// codechi:test zut
use super::{meet_said, FaultMet, FaultsMet};
use crate::unwritten::Unwritten;
use std::time::Duration;

#[test]
fn every_fault_line_said_is_met() {
    let blocked = crate::answered::answered(Err(Unwritten::Blocked), 0, || None).1.join("\n");
    for (case, text, expected) in [
        ("an ended message", "4:unknown verb x.\ntool fault: usage; slower path: cjin --help", &[("ccjin", "usage")][..]),
        (
            "two fault lines",
            "4:tool fault: ting-not-ready; slower path: wait\nmore\ntool fault: git; slower path: again\nlast",
            &[("ccting", "ting-not-ready"), ("ccjin", "git")],
        ),
        ("said by cjin", "cjin: tool fault: no-ting; slower path: ccting init /r", &[("ccting", "no-ting")]),
        ("no fault line", "4:the tool fault: usage was not met\nnothing else", &[]),
        ("the answer not read", blocked.as_str(), &[("ccjin", "output-blocked")]),
    ] {
        let faults = FaultsMet::new();
        meet_said(&faults, text, Duration::from_secs(7));
        let expected: Vec<_> = expected.iter().map(|&(tool, reason)| FaultMet {
            tool,
            reason: reason.into(),
            subject: None,
            met: Duration::from_secs(7),
        }).collect();
        assert_eq!(faults.take(), expected, "{case}");
    }
}
