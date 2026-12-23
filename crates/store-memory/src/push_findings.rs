use super::State;
use cjin_store::Finding;

pub(super) fn push_findings(state: &mut State, findings: &[Finding]) {
    for finding in findings {
        state.seq += 1;
        match finding {
            Finding::Feedback { kind, tests, message } => {
                state.findings.retain(|(k, _, t, _)| k != kind || t.as_deref() != Some(*tests));
                state.findings.push(((*kind).into(), message.clone(), Some(tests.to_vec()), state.seq));
            }
            Finding::Event { kind, message, .. } => state.findings.push(((*kind).into(), message.clone(), None, state.seq)),
        }
    }
}

#[cfg(test)]
#[path = "push_findings_tests.rs"]
mod tests;
