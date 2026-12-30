use super::reason_json::reason_json;
use super::{result_id, CheckDeadline, Report};
use cjin_cases::bound_message;
use super::{NotKept, NotKeptReason};
use serde_json::{json, Value};

impl Report {
    pub fn json(&self) -> String {
        let mut tests: Vec<_> = self
            .answered
            .iter()
            .map(|(case, a)| {
                let mut row = entry(&case.id, result_id(&a.result_id), &a.outcome, None, true, &[], &a.message);
                row["reason"] = reason_json(a.reason.as_ref());
                row
            })
            .collect();
        tests.extend(self.ran.iter().map(|r| {
            let why = if r.outcome == "skipped" { Vec::new() } else { crate::why_lines::why_lines(r) };
            let mut row = entry(&r.case.id, result_id(&r.result_id), &r.outcome, r.seconds, false, &why, &r.output);
            row["reason"] = reason_json(r.reason.as_ref().filter(|_| r.outcome != "skipped"));
            with_not_kept(row, self.not_kept.get(&r.case.id))
        }));
        tests.extend(self.pending.iter().map(|(case, why)| {
            with_not_kept(
                entry(&case.id, None, "unproven", None, false, &cjin_cases::shown_reasons(why), ""),
                self.not_kept.get(&case.id),
            )
        }));
        let skipped = self.skipped();
        let (ending, others) = self.ending_faults();
        let faults = others.iter().chain(ending.filter(|_| self.exit != 4)).map(cjin_cases::ToolFault::line);
        let report = json!({
            "exit": self.exit, "inventory": (!self.plan && !self.total_unknown).then_some(self.inventory), "answered": self.answered.len() + self.held,
            "ran": self.ran.len() - skipped.len(), "skipped": skipped, "remaining": self.remaining, "tests": tests, "refusal": self.shown_refusal(),
            "fault": ending.filter(|_| self.exit == 4).map(cjin_cases::ToolFault::json),
            "stop_line": self.stop_line.as_deref().filter(|_| self.exit == 1),
            "work_stopped": self.work_stopped(),
            "check_deadline": self.check_deadline.as_ref().map(CheckDeadline::json),
            "left_out": self.left_out.iter().map(|(test, path)| json!({"test": test, "path": path})).collect::<Vec<_>>(),
            "findings": self.shown_findings().cloned()
                .chain(self.stop_line.iter().filter(|_| self.exit == 4).cloned()).chain(faults).collect::<Vec<_>>(),
            "feedback": self.feedback.iter().map(|f| f.json()).collect::<Vec<_>>(),
            "receipts": self.receipts, "not_run": self.not_run, "planned": self.planned, "size": self.size, "wide": self.wide,
            "set_aside": self.set_aside.as_ref().map(|(old, new)| json!({"old": old.to_string_lossy(), "new": new.to_string_lossy()})),
            "default_base": self.default_base
        });
        report.to_string()
    }
}

fn with_not_kept(mut row: Value, not_kept: Option<&NotKept>) -> Value {
    if let Some(not_kept) = not_kept {
        let reason = match not_kept.reason {
            NotKeptReason::Untracked => "untracked",
            NotKeptReason::Changed => "changed",
        };
        row["not_kept"] = json!({"reason": reason, "path": not_kept.path});
    }
    row
}

fn entry(test: &str, id: Option<&str>, outcome: &str, seconds: Option<f64>, answered: bool, why: &[String], output: &str) -> Value {
    let mut row = json!({"test": test, "result_id": id, "outcome": outcome, "seconds": seconds,
           "answered": answered, "disputed": outcome == "disputed", "why": why});
    if !matches!(outcome, "pass" | "unproven" | "skipped") && !output.trim().is_empty() {
        row["message"] = Value::String(bound_message(output.trim()));
    }
    row
}
