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
    let mut counted = 0;
    let reasons: Vec<_> = value["completeness"]["reasons"].as_array().into_iter().flatten()
        .filter_map(|reason| {
            let kind = reason["kind"].as_str()?;
            let detail = reason["detail"].as_str().unwrap_or_default();
            if kind == "stale" {
                if let Some(mut names) = named_files(detail) {
                    let total = names.len();
                    names.retain(|path| {
                        counted += 1;
                        !is_left_out(path, left_out)
                    });
                    if names.is_empty() {
                        return None;
                    }
                    if names.len() < total {
                        return Some(format!("stale: {}", names.join(", ")));
                    }
                }
            }
            Some(if detail.is_empty() { kind.to_string() } else { format!("{kind}: {detail}") })
        }).collect();
    if !reasons.is_empty() {
        return Some(reasons.join("; "));
    }
    if counted > 0 && counted >= pending {
        return None;
    }
    Some(match pending {
        0 => "stale: Ting's index has not caught up with the working tree".to_string(),
        1 => "stale: 1 file pending in Ting's index".to_string(),
        n => format!("stale: {n} files pending in Ting's index"),
    })
}
