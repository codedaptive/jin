use cjin_ting::{is_left_out, named_files};
use serde_json::Value;
use std::collections::BTreeSet;

pub(crate) fn still_behind(value: &Value, success: bool, left_out: &BTreeSet<String>) -> Option<String> {
    let fresh = value["fresh"].as_bool().unwrap_or(success);
    let pending = value["pending"].as_u64().unwrap_or(0);
    if fresh && pending == 0 {
        return None;
    }
    reasons(value, pending, left_out)
}

fn reasons(value: &Value, pending: u64, left_out: &BTreeSet<String>) -> Option<String> {
    let mut counted = BTreeSet::new();
    let reasons: Vec<_> = value["completeness"]["reasons"].as_array().into_iter().flatten()
        .filter_map(|reason| {
            match (reason["kind"].as_str()?, reason["detail"].as_str().unwrap_or_default()) {
                (kind, "") => Some(kind.to_string()),
                ("stale", detail) => stale_reason(detail, left_out, &mut counted),
                (kind, detail) => Some(format!("{kind}: {detail}")),
            }
        }).collect();
    if !reasons.is_empty() {
        return Some(reasons.join("; "));
    }
    pending_reason(pending, counted.len())
}

fn stale_reason<'a>(detail: &'a str, left_out: &BTreeSet<String>, counted: &mut BTreeSet<&'a str>) -> Option<String> {
    if let Some(mut names) = named_files(detail) {
        counted.extend(names.iter().copied());
        let total = names.len();
        names.retain(|path| !is_left_out(path, left_out));
        if names.is_empty() {
            return None;
        }
        if names.len() < total {
            return Some(format!("stale: {}", names.join(", ")));
        }
    }
    Some(format!("stale: {detail}"))
}

fn pending_reason(pending: u64, counted: usize) -> Option<String> {
    if counted > 0 && usize::try_from(pending).is_ok_and(|n| counted >= n) {
        return None;
    }
    Some(match pending {
        0 => "stale: Ting's index has not caught up with the working tree".to_string(),
        1 => "stale: 1 file pending in Ting's index".to_string(),
        n => format!("stale: {n} files pending in Ting's index"),
    })
}
