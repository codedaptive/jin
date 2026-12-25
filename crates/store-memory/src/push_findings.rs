use super::State;
use cjin_store::{now_ms, Finding};

pub(super) fn push_findings(state: &mut State, findings: &[Finding]) {
    for finding in findings {
        let (kind, message, tests) = match finding {
            Finding::Feedback { kind, tests, message } => {
                if let Some(index) = state.findings.iter().position(|(k, _, t, _)| k == kind && t.as_deref() == Some(*tests)) {
                    if state.findings[index].1 == *message {
                        continue;
                    }
                    state.findings.remove(index);
                }
                (kind, message, Some(tests.to_vec()))
            }
            Finding::Event { kind, message, .. } => (kind, message, None),
        };
        state.seq += 1;
        state.findings.push(((*kind).into(), message.clone(), tests, (now_ms(), state.seq)));
    }
}

#[cfg(test)]
#[path = "push_findings_tests.rs"]
mod tests;
