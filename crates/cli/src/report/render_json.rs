use super::{check_json, Problem, Report};
use crate::json::{json_text, JsonValue};

pub fn render_json(r: &Report, exit: u8, next: &str, saved: Option<JsonValue>) -> String {
    let mut members = vec![
        ("verb".to_string(), JsonValue::Str(r.verb.to_string())),
        ("commit".to_string(), r.commit.clone().map_or(JsonValue::Null, JsonValue::Str)),
        ("checks".to_string(), JsonValue::Arr(r.checks.iter().map(check_json).collect())),
        ("problems".to_string(), JsonValue::Arr(r.problems.iter().map(problem_json).collect())),
        ("partial".to_string(), JsonValue::Bool(r.partial)),
    ];
    if !r.notes.is_empty() {
        members.push(("notes".to_string(), JsonValue::Arr(r.notes.iter().cloned().map(JsonValue::Str).collect())));
    }
    members.push(("exit".to_string(), JsonValue::Int(i64::from(exit))));
    members.push(("next".to_string(), JsonValue::Str(next.to_string())));
    if let Some(s) = saved {
        members.push(("saved".to_string(), s));
    }
    format!("{}\n", json_text(&JsonValue::Obj(members)))
}

fn problem_json(p: &Problem) -> JsonValue {
    JsonValue::Obj(vec![
        ("file".to_string(), JsonValue::Str(p.file.clone())),
        ("line".to_string(), JsonValue::Int(i64::from(p.line))),
        ("col".to_string(), JsonValue::Int(i64::from(p.col))),
        ("what".to_string(), JsonValue::Str(p.what.clone())),
        ("fix".to_string(), JsonValue::Str(p.fix.clone())),
    ])
}
