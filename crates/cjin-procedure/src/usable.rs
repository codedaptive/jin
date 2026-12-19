use cjin_ting::Reach;
use std::collections::BTreeSet;
use std::path::Path;

pub(crate) fn usable(top: &Path, reach: &Reach, left_out: &BTreeSet<String>) -> Result<(), String> {
    let held = reach.stale.iter().filter(|file| !left_out.contains(*file));
    let ignore_stale = !reach.stale.is_empty() && held.clone().next().is_none();
    let notes = reach.notes.iter().filter(|n| n.stops() && !(ignore_stale && n.kind == "stale"));
    let named = notes.clone().any(|n| n.kind == "stale");
    let mut stops: Vec<String> = notes.map(|n| format!("{}: {}", n.kind, n.detail)).collect();
    if !named {
        stops.extend(held.map(|file| format!("stale: {file}")));
    }
    if stops.is_empty() {
        return Ok(());
    }
    Err(format!("3:Ting's answer cannot be used ({}). Run ccting sync {}, then prove again.", stops.join("; "), top.display()))
}
