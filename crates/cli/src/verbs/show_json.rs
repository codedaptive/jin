//! show_json: one receipt's facts as JSON members, for `ccjin show --json` (spec s6, s7).
use receipts::{verdict_label, FailingTest, Number, Receipt};

use super::command_words::command_words;
use super::cover_takes_in::cover_takes_in;
use crate::json::{json_count, JsonValue};
use crate::proof::tests_not_counted;
use crate::report::number_json;

/// The facts `show_plain` writes, as members in a fixed order: receipt, shared, check, verdict, reason,
/// exit_code, code, command, platform, machine, tools, tests, numbers, log. The code object ends with `also` (an
/// array), `starts` (a string, or null) and `pins` (an array), from `cover_takes_in` (spec s8), always present. The
/// tests object opens with `"not_counted": true` in place of passed, failed and skipped when the receipt's tests were
/// not counted (`tests_not_counted`, spec s10), and a `measure` receipt shows no tests count (spec s7). `numbers` is
/// always present: `[{name, value, unit}]` (`number_json`) for a measure's named numbers, empty when there are none.
/// The verb adds its own members around them.
pub fn show_json(receipt: &Receipt, shared: bool, numbers: &[Number]) -> Vec<(String, JsonValue)> {
    let check = &receipt.check;
    let code = &receipt.code;
    let tests = &receipt.tests;
    let check_obj = obj(vec![
        ("id", text(&check.id)),
        ("kind", text(&check.kind)),
        ("level", check.level.as_deref().map_or(JsonValue::Null, text)),
    ]);
    let [(_, also), (_, starts), (_, pins)] = cover_takes_in(receipt);
    let code_obj = obj(vec![
        ("before", text(&code.before)),
        ("after", text(&code.after)),
        ("commit", code.commit.as_deref().map_or(JsonValue::Null, text)),
        ("clean", code.clean.map_or(JsonValue::Null, JsonValue::Bool)),
        ("sealed", JsonValue::Bool(code.sealed)),
        ("cover", text(&code.cover)),
        ("paths", texts(&code.paths)),
        ("also", texts(&also)),
        ("starts", starts.first().map_or(JsonValue::Null, |start| text(start))),
        ("pins", texts(&pins)),
    ]);
    let mut tests_members = if tests_not_counted(receipt) {
        vec![("not_counted", JsonValue::Bool(true))]
    } else if check.kind == "measure" {
        Vec::new()
    } else {
        vec![
            ("passed", json_count(tests.passed)),
            ("failed", json_count(tests.failed)),
            ("skipped", json_count(tests.skipped)),
        ]
    };
    tests_members.extend([
        ("failures", failing(&tests.failures)),
        ("flaky", failing(&receipt.flaky)),
        ("gone", texts(&tests.missing)),
    ]);
    let tools = receipt.tools.iter().map(|(name, version)| (name.clone(), text(version))).collect();
    let members = vec![
        ("receipt", text(&receipt.id)),
        ("shared", JsonValue::Bool(shared)),
        ("check", check_obj),
        ("verdict", text(verdict_label(receipt.outcome.verdict))),
        ("reason", text(&receipt.outcome.reason)),
        ("exit_code", receipt.outcome.exit_code.map_or(JsonValue::Null, |n| JsonValue::Int(i64::from(n)))),
        ("code", code_obj),
        ("command", command_words(&check.definition).map_or(JsonValue::Null, |words| texts(&words))),
        ("platform", text(&receipt.platform)),
        ("machine", text(&receipt.machine)),
        ("tools", JsonValue::Obj(tools)),
        ("tests", obj(tests_members)),
        ("numbers", JsonValue::Arr(numbers.iter().map(number_json).collect())),
        ("log", obj(vec![("chars", json_count(receipt.log.chars))])),
    ];
    members.into_iter().map(|(key, value)| (key.to_owned(), value)).collect()
}

fn failing(list: &[FailingTest]) -> JsonValue {
    JsonValue::Arr(
        list.iter()
            .map(|f| obj(vec![("name", text(&f.name)), ("place", text(&f.place)), ("message", text(&f.message))]))
            .collect(),
    )
}

fn text(s: &str) -> JsonValue {
    JsonValue::Str(s.to_owned())
}

fn texts(items: &[String]) -> JsonValue {
    JsonValue::Arr(items.iter().map(|s| text(s)).collect())
}

fn obj(members: Vec<(&str, JsonValue)>) -> JsonValue {
    JsonValue::Obj(members.into_iter().map(|(key, value)| (key.to_owned(), value)).collect())
}
