//! file_into_moot: what MOOT-aware mode files after a call has written its answer (spec s16).
//!
//! No sibling ZUT: it reads files and starts programs. integration::moot_mode_tests proves it; its pure parts each
//! have their own tests.
use super::{days_to_file, day_summary, event_content, file_memory, file_memory_args, moot_day_line, moot_paused};
use super::{moot_switch, MootEnv, MootEvent};
use crate::home::{append_state_log, read_state_log, read_user_config};
use crate::savings::{repository_name, savings_switch, utc_rfc3339};
use ccvcslib::{GitVcs, Vcs};
use procio::Cmd;
use receipts::{host_name, scrub_text, ScrubContext};
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

/// All of one call's filings share this limit; what is not filed by then is dropped.
const LIMIT: Duration = Duration::from_secs(10);
/// How long a filing that timed out pauses the mode.
const PAUSE_SECS: u64 = 3_600;

/// Files the call's `events` for the repository holding `folder`, then that repository's summary of each of the 7
/// days before today not yet filed, when the mode is on (`moot_switch` over the config under `home` and
/// `env.moot_var`), `mootx01` is on `env.path`, and the mode is not paused (moot-paused in the state folder
/// `state`). Nothing starts before `mootx01` is found. The events are one memory, filed only when there are any, at
/// `now_unix`; each summary is one, at its day's start, after the day is marked in moot-days, and only with `state`
/// set and `stats` on. Every content filed is scrubbed, a commit aside. A filing that times out pauses the mode for
/// an hour and ends the call's filing. A filing skipped because the limit is used up does not pause. Any other
/// failure drops that one filing silently and the call's later filings still run. Nothing is written to stdout or
/// stderr, ever.
pub fn file_into_moot(
    events: &[MootEvent],
    folder: &Path,
    home: Option<&Path>,
    state: Option<&Path>,
    env: &MootEnv,
    now_unix: u64,
) {
    let config = read_user_config(home);
    if !moot_switch(config.as_deref(), env.moot_var.as_deref()) {
        return;
    }
    let Some(path) = env.path.as_deref() else { return };
    let Some(program) = procio::which_for(&Cmd { env: vec![("PATH".into(), path.to_owned())], ..Cmd::new("mootx01") })
    else {
        return;
    };
    if moot_paused(state.and_then(|s| fs::read_to_string(s.join("moot-paused")).ok()).as_deref(), now_unix) {
        return;
    }
    let vcs = GitVcs::default();
    let Ok(top) = vcs.working_copy_root(folder) else { return };
    let commit = vcs.revision(&top).ok().map(|revision| revision.0);
    let top_text = top.display().to_string();
    let repo = repository_name(&top_text);
    let deadline = Instant::now() + LIMIT;
    let scrub = ScrubContext { repo_root: top.clone(), host_name: host_name(), env_values: env.env_values.clone() };
    // True when the filing timed out: the mode is paused and the call files nothing more.
    let file = |subject: String, content: String, time: u64| {
        let timed_out = file_memory(&program, path, &file_memory_args(&repo, &subject, &content, time), deadline);
        if timed_out {
            append_state_log(state, "moot-paused", &utc_rfc3339(now_unix + PAUSE_SECS));
        }
        timed_out
    };
    if !events.is_empty() {
        let content = event_content(events, commit.as_deref(), &scrub);
        if file(format!("ccjin events: {} in {repo}", events.len()), content, now_unix) {
            return;
        }
    }
    let Some(state) = state.filter(|_| savings_switch(config.as_deref(), "stats").0 != Some(false)) else { return };
    let log = read_state_log(Some(state), "runs.jsonl").unwrap_or_default();
    let filed = fs::read_to_string(state.join("moot-days")).unwrap_or_default();
    for day in days_to_file(&log, &top_text, &filed, now_unix) {
        append_state_log(Some(state), "moot-days", &moot_day_line(day, &top_text));
        let subject = format!("ccjin summary of {} in {repo}", &utc_rfc3339(day)[..10]);
        if file(subject, scrub_text(&day_summary(&log, &top_text, day), &scrub), day) {
            return;
        }
    }
}
