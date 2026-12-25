use super::{now_ms::now_ms, State};
use cjin_store::Finding;

pub(super) fn push_findings(state: &mut State, findings: &[Finding]) {
    for finding in findings {
        state.seq += 1;
        let key = (now_ms(), state.seq);
        match finding {
            Finding::Feedback { kind, tests, message } => {
                state.findings.retain(|(k, _, t, _)| k != kind || t.as_deref() != Some(*tests));
                state.findings.push(((*kind).into(), message.clone(), Some(tests.to_vec()), key));
            }
            Finding::Event { kind, message, .. } => state.findings.push(((*kind).into(), message.clone(), None, key)),
        }
    }
}

#[cfg(test)]
#[path = "push_findings_tests.rs"]
mod tests;
