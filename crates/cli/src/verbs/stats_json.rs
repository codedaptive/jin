use crate::json::{json_count, json_text, JsonValue};
use crate::savings::{Stats, StatsTotals};

/// `ccjin stats`'s JSON answer for `stats` over the window starting at `since`, with its exit code and next step:
/// one object on one line, then "\n": verb, since, record, the seven totals, repositories (name, then the same
/// seven), exit, next.
pub(crate) fn stats_json(stats: &Stats, since: &str, code: u8, next: &str) -> String {
    let mut members = vec![
        member("verb", JsonValue::Str("stats".to_owned())),
        member("since", JsonValue::Str(since.to_owned())),
        member("record", JsonValue::Bool(stats.recorded)),
    ];
    members.extend(totals(&stats.total));
    let repositories = stats.repositories.iter().map(|(name, t)| {
        let mut repository = vec![member("name", JsonValue::Str(name.clone()))];
        repository.extend(totals(t));
        JsonValue::Obj(repository)
    });
    members.push(member("repositories", JsonValue::Arr(repositories.collect())));
    members.push(member("exit", JsonValue::Int(i64::from(code))));
    members.push(member("next", JsonValue::Str(next.to_owned())));
    format!("{}\n", json_text(&JsonValue::Obj(members)))
}

fn totals(t: &StatsTotals) -> Vec<(String, JsonValue)> {
    vec![
        member("calls", json_count(t.calls)),
        member("checks_run", json_count(t.checks_run)),
        member("checks_answered", json_count(t.checks_answered)),
        member("share_answered", json_count(t.share_answered)),
        member("answered_unmeasured", json_count(t.answered_unmeasured)),
        member("seconds_running", json_count(t.seconds_running)),
        member("seconds_saved", json_count(t.seconds_saved)),
    ]
}

fn member(key: &str, value: JsonValue) -> (String, JsonValue) {
    (key.to_owned(), value)
}
