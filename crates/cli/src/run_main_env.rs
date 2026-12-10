//! run_main_env: one call of `ccjin`, from its arguments to what it prints, logs, files into MOOT and exits with.
use crate::args::parse_args;
use crate::home::{append_state_log, read_user_config, state_dir};
use crate::moot::{file_into_moot, MootEnv};
use crate::savings::{runs_line, savings_log_line, savings_switch};
use crate::seam::Proving;
use crate::verbs::{dispatch, usage_answer};
use std::io::Write;
use std::path::Path;

/// Parses `args` (without the program name), answers through `world` for `folder` in `session`, writes the answer
/// to `out` and `err`, and returns the exit code. An answer that carries a saving or a line for the record of runs
/// (a `ccjin run` call that does not exit 2, see `verb_run`) reads the user's config under `home` once; a config
/// it ignores is one warning line on `err` and leaves both switches on. A saving, which needs a session, has the
/// tokens-saved line, first on `out` unless `savings_line` is off, and one line in savings.jsonl whatever the
/// switch. The record of runs gets one line in runs.jsonl unless `stats` is off. Both logs, and the record
/// `ccjin stats` reads, are in the state folder `state_dir` works out from `home` and `local_app_data` (None:
/// `<home>/.local/state/ccjin` on every system). Both lines are stamped `now_unix`. Write failures are not reported:
/// the exit code is the answer's. After the answer is written and flushed, a `run`, `learn` or `reproduce` call that
/// does not exit 2 hands its events to `file_into_moot` with `moot`, the caller's environment as MOOT-aware mode
/// reads it; that writes nothing to `out` or `err` and leaves the exit code alone.
// Each argument is a separate input the binary and the tests pass in; a struct would change every call site.
#[allow(clippy::too_many_arguments)]
pub fn run_main_env(
    args: &[String],
    world: &dyn Proving,
    folder: &Path,
    home: Option<&Path>,
    local_app_data: Option<&Path>,
    session: Option<&str>,
    now_unix: u64,
    moot: &MootEnv,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> u8 {
    let state = home.map(|h| state_dir(h, local_app_data, cfg!(windows)));
    let answer = match parse_args(args) {
        Ok(cmd) => dispatch(&cmd, world, folder, state.as_deref(), session, now_unix),
        Err(e) => usage_answer(&e, args.iter().any(|a| a == "--json")),
    };
    if answer.savings.is_some() || answer.runs.is_some() {
        let config = read_user_config(home);
        let (line_on, warning) = savings_switch(config.as_deref(), "savings_line");
        if let Some(w) = warning {
            let _ = writeln!(err, "{w}");
        }
        let folder = folder.display().to_string();
        if let Some(s) = &answer.savings {
            if let Some(line) = answer.line.as_deref().filter(|_| line_on) {
                let _ = writeln!(out, "{line}");
            }
            let line = savings_log_line(now_unix, &folder, s.output_tokens, s.baseline_tokens);
            append_state_log(state.as_deref(), "savings.jsonl", &line);
        }
        if let Some(runs) = answer.runs.as_ref().filter(|_| savings_switch(config.as_deref(), "stats").0) {
            append_state_log(state.as_deref(), "runs.jsonl", &runs_line(now_unix, &folder, session, runs));
        }
    }
    let _ = out.write_all(answer.stdout.as_bytes());
    let _ = err.write_all(answer.stderr.as_bytes());
    let _ = out.flush();
    let _ = err.flush();
    if let Some(events) = answer.moot.as_deref().filter(|_| answer.code != 2) {
        file_into_moot(events, folder, home, state.as_deref(), moot, now_unix);
    }
    answer.code
}
