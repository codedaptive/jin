//! reproduce_json: the JSON answer of `tn reproduce` (spec s14), the same facts as its plain answer.
use super::{check_json, PastNumber, ReproduceReport};
use crate::json::{json_text, JsonValue};
use receipts::{Number, Repeated};

/// One compact object and a newline, its members in this order: verb, check, repeats (`{"receipt": id}` or
/// `{"claim": {name, value, unit}}`), tolerance as a fraction, agreed, past (`[{name, first, second}]`, each value as
/// `{value, unit}`, a missing second as null), cannot (null when it can), unkept (null when the receipt was
/// written), exit (`code`) and next.
pub fn reproduce_json(r: &ReproduceReport, code: u8, next: &str) -> String {
    let repeats = match &r.repeats {
        Repeated::Receipt(id) => obj(vec![("receipt", text(id))]),
        Repeated::Claim(n) => obj(vec![(
            "claim",
            obj(vec![("name", text(&n.name)), ("value", JsonValue::Num(n.value)), ("unit", text(&n.unit))]),
        )]),
    };
    let object = obj(vec![
        ("verb", text("reproduce")),
        ("check", check_json(&r.check)),
        ("repeats", repeats),
        ("tolerance", JsonValue::Num(r.tolerance)),
        ("agreed", JsonValue::Bool(r.agreed)),
        ("past", JsonValue::Arr(r.past.iter().map(past_json).collect())),
        ("cannot", r.cannot.as_deref().map_or(JsonValue::Null, text)),
        ("unkept", r.unkept.as_deref().map_or(JsonValue::Null, text)),
        ("exit", JsonValue::Int(i64::from(code))),
        ("next", text(next)),
    ]);
    format!("{}\n", json_text(&object))
}

fn past_json(p: &PastNumber) -> JsonValue {
    obj(vec![
        ("name", text(&p.first.name)),
        ("first", value_json(&p.first)),
        ("second", p.second.as_ref().map_or(JsonValue::Null, value_json)),
    ])
}

fn value_json(n: &Number) -> JsonValue {
    obj(vec![("value", JsonValue::Num(n.value)), ("unit", text(&n.unit))])
}

fn obj(members: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Obj(members.into_iter().map(|(key, value)| (key.to_string(), value)).collect())
}

fn text(s: &str) -> JsonValue {
    JsonValue::Str(s.to_string())
}
