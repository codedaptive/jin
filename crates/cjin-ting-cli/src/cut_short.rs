use cjin_ting::NotReady;
use std::collections::BTreeSet;

pub(crate) fn cut_short(
    leaves: &BTreeSet<String>,
    declarations: bool,
    names: &[String],
    partial: bool,
) -> NotReady {
    let kind = if declarations { "declarations" } else { "mentions" };
    let mut names = names.to_vec();
    names.sort();
    names.dedup();
    let names = names.join(", ");
    if leaves.is_empty() {
        return NotReady::CutShort(format!("ccting grep did not answer for the {kind} of {names} before the window ran out"));
    }
    let leaves = leaves.iter().map(|leaf| if leaf.is_empty() { "." } else { leaf }).collect::<Vec<_>>().join(", ");
    let partial = if partial { "; the window ran out, so the list may be partial" } else { "" };
    NotReady::CutShort(format!("ccting grep cut its answer short at {leaves} for the {kind} of {names}{partial}"))
}
