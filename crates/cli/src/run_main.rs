//! run_main: one call of `tn`, from its arguments to what it prints, logs and exits with.
use crate::args::{parse_args, UsageError};
use crate::exit::ExitStatus;
use crate::home::{append_savings_log, read_user_config};
use crate::json::{json_text, JsonValue};
use crate::savings::{savings_log_line, savings_switch};
use crate::seam::Proving;
use crate::verbs::{dispatch, Answer};
use std::io::Write;
use std::path::Path;

/// Parses `args` (without the program name), answers through `world` for `folder`, writes the answer to `out` and
/// `err`, and returns the exit code. When the answer carries a saving, the user's config under `home` decides
/// whether the tokens-saved line goes first on `out` (a config it ignores is one warning line on `err`), and one
/// line is appended to the savings log whatever the switch, stamped `now_unix`. Write failures are not reported:
/// the exit code is the answer's.
pub fn run_main(
    args: &[String],
    world: &dyn Proving,
    folder: &Path,
    home: Option<&Path>,
    now_unix: u64,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let answer = match parse_args(args) {
        Ok(cmd) => dispatch(&cmd, world, folder),
        Err(e) => usage_answer(&e, args.iter().any(|a| a == "--json")),
    };
    if let Some(s) = answer.savings {
        let (on, warning) = savings_switch(read_user_config(home).as_deref());
        if let Some(w) = warning {
            let _ = writeln!(err, "{w}");
        }
        if let Some(line) = answer.line.as_deref().filter(|_| on) {
            let _ = writeln!(out, "{line}");
        }
        let folder = folder.display().to_string();
        append_savings_log(home, &savings_log_line(now_unix, &folder, s.output_tokens, s.baseline_tokens));
    }
    let _ = out.write_all(answer.stdout.as_bytes());
    let _ = err.write_all(answer.stderr.as_bytes());
    let _ = out.flush();
    let _ = err.flush();
    answer.code
}

/// A command line tn cannot act on: exit 2, the fix as the next step.
fn usage_answer(e: &UsageError, json: bool) -> Answer {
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
        format!("tn: {}\nnext: {}\n", e.what, e.fix)
    };
    Answer { stdout, code, ..Answer::default() }
}
