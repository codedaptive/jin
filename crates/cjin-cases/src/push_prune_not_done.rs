use crate::prune_not_done::prune_not_done;
use crate::prune_not_done_prefix::PRUNE_NOT_DONE;

pub fn push_prune_not_done(findings: &mut Vec<String>, reason: &str) {
    if !findings.iter().any(|finding| finding.starts_with(PRUNE_NOT_DONE)) {
        findings.push(prune_not_done(reason));
    }
}
