use crate::{calls_for_catch_up::calls_for_catch_up, not_read_in_time::not_read_in_time, part::part,
    required_fields::required_fields, status_gap::StatusGap, unknown_form::unknown_form};
use cjin_ting::{NotReady, NotYetWhy::{Building, Queued}};
use serde_json::Value;

type Verdict = (NotReady, StatusGap);
type Judgement = (NotReady, StatusGap, Vec<String>);
const JOBS: [[&str; 2]; 2] = [["layerBuild", "layerBuild.state"], ["indexSync", "indexSync.state"]];

pub(crate) fn status_keys(status: &Value, stdout: &str, late: &[&str]) -> (Option<Verdict>, Vec<String>) {
    if JOBS.iter().any(|[name, _]| !status[name]["queuePlace"].is_null() && status[name]["queuePlace"].as_u64().is_none()) {
        return (Some((unknown_form(stdout), StatusGap::Unread)), vec![]);
    }
    let mut jobs: Vec<_> = JOBS.into_iter()
        .filter_map(|names| state_not_text(status, names, stdout))
        .collect();
    if let Some(i) = jobs.iter().position(|(_, gap, _)| *gap != StatusGap::Late) {
        let (answer, gap, parts) = jobs.remove(i);
        return (Some((answer, gap)), parts);
    }
    let job = jobs.into_iter().next().map(|(answer, gap, _)| (answer, gap));
    let (flight, mut parts) = shown_in_flight(status, late);
    let (layer, more) = layer_work(status, late);
    parts.extend(more);
    (job.or(flight).or(layer), parts)
}

fn state_not_text(status: &Value, names: [&str; 2], stdout: &str) -> Option<Judgement> {
    let [name, state_name] = names;
    let job = &status[name];
    if job.is_null() || job["state"].is_string() {
        return None;
    }
    if !job.is_object() {
        return Some((unknown_form(stdout), StatusGap::Unread, vec![part(name, job)]));
    }
    if !job["state"].is_null() {
        return Some((unknown_form(stdout), StatusGap::Unread, vec![part(state_name, &job["state"])]));
    }
    let Some(late) = not_read_in_time(status, &names.map(|key| (key, key))) else {
        return Some((unknown_form(stdout), StatusGap::Unread, vec![]));
    };
    let answer = required_fields("status", &[(state_name, late.is_empty())], &late).err()?;
    if late.is_empty() {
        return Some((answer, StatusGap::Unread, vec![]));
    }
    Some((answer, StatusGap::Late, vec![]))
}

fn shown_in_flight(status: &Value, late: &[&str]) -> (Option<Verdict>, Vec<String>) {
    let mut parts = Vec::new();
    let mut first = None;
    for [name, path] in JOBS {
        let job = &status[name];
        let why = match job["state"].as_str() {
            Some("queued") => job["queuePlace"].as_u64().map_or(Building, Queued),
            Some("running") => Building,
            _ => continue,
        };
        first.get_or_insert(why);
        parts.push(part(path, &job["state"]));
    }
    if status["indexJob"] == "rebuildingOrRemoving" {
        parts.push(part("indexJob", &status["indexJob"]));
    }
    if status["rebuildInProgress"] == true && !late.contains(&"rebuildInProgress") {
        parts.push(part("rebuildInProgress", &status["rebuildInProgress"]));
    }
    if status["index"]["state"] == "indexing" && !late.contains(&"state") {
        parts.push(part("index.state", &status["index"]["state"]));
    }
    let verdict = (!parts.is_empty()).then(|| (NotReady::NotYet(first.unwrap_or(Building)), StatusGap::Read));
    (verdict, parts)
}

fn layer_work(status: &Value, late: &[&str]) -> (Option<Verdict>, Vec<String>) {
    let layer = &status["layerBuild"];
    let state = &layer["state"];
    let own = match state.as_str() {
        None | Some("built" | "queued" | "running") => None,
        Some("partial") => late.is_empty().then(|| catch_up_or(
            status, late, NotReady::Incomplete(layer_text(layer, "layer build partial")), StatusGap::Read,
        )),
        Some("failed") => Some(catch_up_or(
            status, late, NotReady::Failed(layer_text(layer, "layer build failed")), StatusGap::Settled,
        )),
        Some(_) => Some(unknown_state(status, late)),
    };
    let sync = index_work(status, late);
    let mut parts = Vec::new();
    if own.is_some() || state == "partial" {
        parts.push(part("layerBuild.state", state));
    }
    if sync.is_some() {
        parts.push(part("indexSync.state", &status["indexSync"]["state"]));
    }
    let verdict = if state == "partial" || own.is_none() { sync.or(own) } else { own };
    (verdict, parts)
}

fn layer_text(layer: &Value, head: &str) -> String {
    match layer["message"].as_str() {
        Some(text) => format!("{head}: {text}"),
        None => head.into(),
    }
}

fn index_work(status: &Value, late: &[&str]) -> Option<Verdict> {
    match status["indexSync"]["state"].as_str() {
        None | Some("queued" | "running") => None,
        Some(_) => Some(unknown_state(status, late)),
    }
}

fn unknown_state(status: &Value, late: &[&str]) -> Verdict {
    catch_up_or(status, late, NotReady::NotYet(Building), StatusGap::UnknownState)
}

fn catch_up_or(status: &Value, late: &[&str], answer: NotReady, gap: StatusGap) -> Verdict {
    calls_for_catch_up(status, late).map_or((answer, gap), |stale| (stale, StatusGap::Read))
}
