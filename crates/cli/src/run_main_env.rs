//! run_main_env: one call of `ccjin`, from its arguments and environment to what it prints, logs, files into MOOT
//! and exits with.
use crate::args::parse_args;
use crate::home::{append_state_log, read_user_config, state_dir};
use crate::moot::{file_into_moot, MootEnv};
use crate::savings::{runs_line, savings_line_on, savings_log_line, savings_switch};
use crate::seam::Proving;
use crate::verbs::{dispatch, usage_answer};
use std::io::Write;
use std::path::Path;

/// Parses `args` (without the program name), answers through `world` for `folder` in `session`, writes the answer
/// to `out` and `err`, and returns the exit code. An answer that carries a saving or a line for the record of runs
/// (a `ccjin run` call, unless it exits 2 with no check answered or run, see `verb_run`) reads the user's config
/// under `home` once; a config it ignores is one warning line on `err`, leaves the tokens-saved line off unless
/// `CCJIN_TOKENS_SAVED=1`, and leaves the record of runs on. The tokens-saved line is off by default and printed
/// first on `out` only where it is switched on (spec s16, `savings_line_on`): `tokens_saved` (the value of
/// `CCJIN_TOKENS_SAVED`) `1` or `0` decides; else the file's `savings_line`, false for an ignored file; else on in a
/// session. A saving is recorded whatever the switch: one line in savings.jsonl, naming the repository's top
/// folder. The record of runs gets one line in runs.jsonl unless the file sets `stats = false`. Both logs, and the
/// record `ccjin stats` reads, are in the state folder `state_dir` works out from `home` and `local_app_data` (None:
/// `<home>/.local/state/ccjin` on every system). Both lines are stamped `now_unix`. Write failures are not reported:
/// the exit code is the answer's. After the answer is written and flushed, an answer that carries events (the verb
/// decides, see `Answer::moot`) hands them to `file_into_moot` with `moot`, the caller's environment as MOOT-aware
/// mode reads it; that writes nothing to `out` or `err` and leaves the exit code alone.
// Each argument is a separate input the binary and the tests pass in; a struct would change every call site.
#[allow(clippy::too_many_arguments)]
pub fn run_main_env(
    args: &[String],
    world: &dyn Proving,
    folder: &Path,
    home: Option<&Path>,
    local_app_data: Option<&Path>,
    session: Option<&str>,
    tokens_saved: Option<&str>,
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
        let (file_line, warning) = savings_switch(config.as_deref(), "savings_line");
        let file_line = if warning.is_some() { Some(false) } else { file_line };
        if let Some(w) = warning {
            let _ = writeln!(err, "{w}");
        }
        let folder = folder.display().to_string();
        if let Some(s) = &answer.savings {
            if let Some(line) = answer.line.as_deref().filter(|_| savings_line_on(file_line, tokens_saved, session)) {
                let _ = writeln!(out, "{line}");
            }
            let top = answer.runs.as_ref().and_then(|r| r.top.as_deref());
            let line = savings_log_line(now_unix, top, &folder, s.output_tokens, s.baseline_tokens);
            append_state_log(state.as_deref(), "savings.jsonl", &line);
        }
        let stats_on = savings_switch(config.as_deref(), "stats").0 != Some(false);
        if let Some(runs) = answer.runs.as_ref().filter(|_| stats_on) {
            append_state_log(state.as_deref(), "runs.jsonl", &runs_line(now_unix, &folder, session, runs));
        }
    }
    let _ = out.write_all(answer.stdout.as_bytes());
    let _ = err.write_all(answer.stderr.as_bytes());
    let _ = out.flush();
    let _ = err.flush();
    if let Some(events) = answer.moot.as_deref() {
        file_into_moot(events, folder, home, state.as_deref(), moot, now_unix);
    }
    answer.code
}
