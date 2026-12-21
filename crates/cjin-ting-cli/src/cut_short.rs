use cjin_ting::NotReady;
use std::collections::BTreeSet;

pub(crate) fn cut_short(
    leaves: &BTreeSet<String>,
    declarations: bool,
    names: &[String],
    partial: bool,
) -> NotReady {
    let leaves = leaves.iter().map(|leaf| if leaf.is_empty() { "." } else { leaf }).collect::<Vec<_>>().join(", ");
    let mut names = names.to_vec();
    names.sort();
    names.dedup();
    let partial = if partial { "; the window ran out, so the list may be partial" } else { "" };
    NotReady::CutShort(format!(
        "ccting grep cut its answer short at {leaves} for the {} of {}{partial}",
        if declarations { "declarations" } else { "mentions" },
        names.join(", "),
    ))
}
