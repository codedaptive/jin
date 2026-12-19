use crate::faults_met::FaultsMet;
use cjin_cases::ToolFault;
use cjin_report::FaultLog;
use std::path::Path;
use std::sync::Mutex;
use std::time::Duration;

#[derive(Default)]
struct Recording(Mutex<Vec<(String, String, String, f64)>>);

impl FaultLog for Recording {
    fn log(&self, tool: &str, reason: &str, folder: &str, minutes_lost: f64) {
        self.0.lock().unwrap().push((tool.into(), reason.into(), folder.into(), minutes_lost));
    }
}

#[test]
fn met_deduplicates_by_tool_and_reason() {
    for (reasons, expected) in [
        (vec!["listing-timeout", "listing-timeout"], vec![("ccjin", "listing-timeout")]),
        (vec!["ting-not-ready", "listing-timeout"], vec![("ccting", "ting-not-ready"), ("ccjin", "listing-timeout")]),
        (vec!["no-ting", "ting-not-ready", "no-ting"], vec![("ccting", "no-ting"), ("ccting", "ting-not-ready")]),
    ] {
        let recording = Recording::default();
        let clock = || Duration::from_secs(90);
        let met = FaultsMet::new(&recording, Path::new("/repo"), &clock);
        for reason in reasons { met.met(reason); }
        let lines = recording.0.lock().unwrap();
        let pairs: Vec<_> = lines.iter().map(|(tool, reason, _, _)| (tool.as_str(), reason.as_str())).collect();
        assert_eq!(pairs, expected);
        assert!(lines.iter().all(|(_, _, folder, minutes)| folder == "/repo" && *minutes == 1.5));
    }
}

#[test]
fn met_since_records_only_new_faults() {
    let recording = Recording::default();
    let clock = || Duration::from_secs(90);
    let met = FaultsMet::new(&recording, Path::new("/repo"), &clock);
    let faults = [ToolFault::new("no-ting", "retry"), ToolFault::new("listing-timeout", "retry")];
    met.met_since(&faults, 1);
    met.met_since(&faults, 99);
    met.met_since(&faults, 1);
    assert_eq!(*recording.0.lock().unwrap(), vec![("ccjin".into(), "listing-timeout".into(), "/repo".into(), 1.5)]);
}
