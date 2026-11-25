//! saved_json: the `saved` member of `ccjin run --json` (spec s16).
use super::{RunCount, Savings};
use crate::json::{json_count, JsonValue};

/// `{"counted": [{"check", "chars", "ran"}, ...], "runs", "runs_made", "runs_answered", "baseline_chars",
/// "output_chars", "baseline_tokens", "output_tokens", "tokens_saved", "percent", "seconds_saved"}`, with `counted`
/// in the order given.
pub fn saved_json(counts: &[RunCount], s: &Savings) -> JsonValue {
    let counted = counts
        .iter()
        .map(|c| {
            JsonValue::Obj(vec![
                ("check".to_string(), JsonValue::Str(c.check.clone())),
                ("chars".to_string(), json_count(c.chars)),
                ("ran".to_string(), JsonValue::Bool(c.ran)),
            ])
        })
        .collect();
    JsonValue::Obj(vec![
        ("counted".to_string(), JsonValue::Arr(counted)),
        ("runs".to_string(), json_count(s.runs)),
        ("runs_made".to_string(), json_count(s.runs_made)),
        ("runs_answered".to_string(), json_count(s.runs_answered)),
        ("baseline_chars".to_string(), json_count(s.baseline_chars)),
        ("output_chars".to_string(), json_count(s.output_chars)),
        ("baseline_tokens".to_string(), json_count(s.baseline_tokens)),
        ("output_tokens".to_string(), json_count(s.output_tokens)),
        ("tokens_saved".to_string(), json_count(s.tokens_saved)),
        ("percent".to_string(), json_count(s.percent)),
        ("seconds_saved".to_string(), json_count(s.seconds_saved)),
    ])
}
