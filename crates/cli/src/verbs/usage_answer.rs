//! usage_answer: the answer to a command line ccjin cannot act on. Tested through run_main_env_tests.rs.
use super::Answer;
use crate::args::UsageError;
use crate::exit::ExitStatus;
use crate::json::{json_text, JsonValue};

/// A command line ccjin cannot act on: exit 2, the fix as the next step.
pub(crate) fn usage_answer(e: &UsageError, json: bool) -> Answer {
    let code = ExitStatus::Usage as u8;
    let stdout = if json {
        let member = |k: &str, v: &str| (k.to_string(), JsonValue::Str(v.to_string()));
        let object = JsonValue::Obj(vec![
            member("error", "usage"),
            member("what", &e.what),
            member("fix", &e.fix),
            ("exit".to_string(), JsonValue::Int(i64::from(code))),
            member("next", &e.fix),
        ]);
        format!("{}\n", json_text(&object))
    } else {
        format!("ccjin: {}\nnext: {}\n", e.what, e.fix)
    };
    Answer { stdout, code, ..Answer::default() }
}
