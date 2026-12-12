use super::{number_json, verdict_word, CheckReport, FailingTest, OtherReceipt, TestCounts};
use crate::json::{json_count, member, JsonValue};
use receipts::{duration_word_text, verdict_label};

pub fn check_json(c: &CheckReport) -> JsonValue {
    let mut members = vec![
        member("id", text(&c.id)),
        member("kind", text(&c.kind)),
        member("level", optional_text(&c.level)),
        member("verdict", text(verdict_word(c.verdict))),
        member("tests", tests_json(c)),
        member("receipt", optional_text(&c.receipt)),
        member("receipt_file", optional_text(&c.receipt_file)),
        member("moved_results", optional_text(&c.moved_results)),
        member("answered", JsonValue::Bool(c.answered)),
        member("ran_seconds", c.ran_seconds.map_or(JsonValue::Null, json_count)),
        member("ran_duration", c.ran_duration.map_or(JsonValue::Null, |w| text(duration_word_text(w)))),
        member("failures", JsonValue::Arr(c.failures.iter().map(failure_json).collect())),
    ];
    if !c.log_tail.is_empty() {
        members.push(member("log_tail", JsonValue::Arr(c.log_tail.iter().map(|line| text(line)).collect())));
    }
    members.extend([
        member("flaky", JsonValue::Arr(c.flaky.iter().map(failure_json).collect())),
        member("gone", JsonValue::Arr(c.gone.iter().map(|g| text(g)).collect())),
        member("reason", optional_text(&c.reason)),
        member("missing_tool", optional_text(&c.missing_tool)),
        member("changed", JsonValue::Arr(c.changed.iter().map(|f| text(f)).collect())),
        member("changed_not_known", JsonValue::Bool(c.changed_not_known)),
        member("receipt_verdict", c.receipt_verdict.map_or(JsonValue::Null, |v| text(verdict_word(v)))),
        member("platform", optional_text(&c.platform)),
        member("covers", JsonValue::Arr(c.covers.iter().map(|p| text(p)).collect())),
        member("local", JsonValue::Bool(c.local)),
        member("in_store_only", JsonValue::Bool(c.in_store_only)),
        member("age_seconds", c.age_seconds.map_or(JsonValue::Null, json_count)),
        member("here", JsonValue::Bool(c.here)),
        member("proof", if c.local_proof { text("local") } else { JsonValue::Null }),
        member("disputed", JsonValue::Arr(c.disputed.iter().map(|t| text(t)).collect())),
        member("owed", JsonValue::Arr(c.owed.iter().map(|p| text(p)).collect())),
        member("others", JsonValue::Arr(c.others.iter().map(other_json).collect())),
        member("replaces", JsonValue::Arr(c.replaces.iter().map(|id| text(id)).collect())),
        member("settles", JsonValue::Arr(c.settles.iter().map(|id| text(id)).collect())),
        member("numbers", JsonValue::Arr(c.numbers.iter().map(number_json).collect())),
        member("notes", JsonValue::Arr(c.notes.iter().map(|n| text(n)).collect())),
        member("caller_env", JsonValue::Arr(c.caller_env.iter().map(|name| text(name)).collect())),
    ]);
    JsonValue::Obj(members)
}

fn other_json(o: &OtherReceipt) -> JsonValue {
    JsonValue::Obj(vec![
        member("platform", text(&o.platform)),
        member("verdict", text(verdict_label(o.verdict))),
        member("receipt", text(&o.receipt)),
    ])
}

fn tests_json(c: &CheckReport) -> JsonValue {
    if c.not_counted {
        return JsonValue::Obj(vec![member("not_counted", JsonValue::Bool(true))]);
    }
    c.tests.map_or(JsonValue::Null, counts_json)
}

fn counts_json(t: TestCounts) -> JsonValue {
    JsonValue::Obj(vec![
        member("passed", json_count(t.passed)),
        member("failed", json_count(t.failed)),
        member("skipped", json_count(t.skipped)),
    ])
}

fn failure_json(f: &FailingTest) -> JsonValue {
    JsonValue::Obj(vec![
        member("name", text(&f.name)),
        member("place", text(&f.place)),
        member("message", text(&f.message)),
    ])
}

fn text(s: &str) -> JsonValue {
    JsonValue::Str(s.to_string())
}

fn optional_text(s: &Option<String>) -> JsonValue {
    s.as_deref().map_or(JsonValue::Null, text)
}
