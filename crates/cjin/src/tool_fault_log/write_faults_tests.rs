// codechi:test zut
use super::{write_faults, FaultLog, FaultMet};
use std::cell::RefCell;
use std::io::{Error, Result};
use std::time::{Duration, UNIX_EPOCH};

struct FakeLog {
    fails: bool,
    lines: RefCell<Vec<String>>,
}

impl FaultLog for FakeLog {
    fn append(&self, line: &str) -> Result<()> {
        let mut lines = self.lines.borrow_mut();
        lines.push(line.into());
        if self.fails { Err(Error::other(format!("denied {}", lines.len()))) } else { Ok(()) }
    }
}

fn fault(tool: &'static str, reason: &str) -> FaultMet {
    FaultMet { tool, reason: reason.into(), subject: None, met: Duration::from_secs(90) }
}

#[test]
fn one_append_per_fault_and_a_failure_said_once() {
    let two = [fault("ccjin", "usage"), fault("ccting", "ting-not-ready")];
    let lines = [
        "{\"time\": \"2026-12-18T19:20:00Z\", \"tool\": \"ccjin\", \"version\": \"2.1.1 (fb7aba6502bc)\", \"reason\": \"usage\", \"folder\": \"/r\", \"minutes_lost\": 1.5}\n",
        "{\"time\": \"2026-12-18T19:20:00Z\", \"tool\": \"ccting\", \"version\": \"unknown\", \"reason\": \"ting-not-ready\", \"folder\": \"/r\", \"minutes_lost\": 1.5}\n",
    ];
    let untraced = ["a", "b"].map(|program| FaultMet {
        subject: Some(program.into()),
        ..fault("ccjin", "untraced")
    });
    let untraced_line = "{\"time\": \"2026-12-18T19:20:00Z\", \"tool\": \"ccjin\", \"version\": \"2.1.1 (fb7aba6502bc)\", \"reason\": \"untraced\", \"folder\": \"/r\", \"minutes_lost\": 1.5}\n";
    for (case, faults, fails, appended, said) in [
        ("no fault", &two[..0], true, &lines[..0], None),
        ("two faults", &two[..], false, &lines[..], None),
        ("two untraced programs", &untraced[..], false, &[untraced_line; 2], None),
        ("a failing log", &two[..], true, &lines[..], Some("cjin: the tool fault log could not be written: denied 1")),
    ] {
        let log = FakeLog { fails, lines: RefCell::default() };
        let version = |tool: &str| -> String {
            if tool == "ccjin" { "2.1.1 (fb7aba6502bc)".into() } else { "unknown".into() }
        };
        let call_start = UNIX_EPOCH + Duration::from_secs(1_797_621_510);
        assert_eq!(write_faults(&log, faults, call_start, &version, "/r").as_deref(), said, "{case}");
        assert_eq!(*log.lines.borrow(), appended, "{case}");
    }
}
