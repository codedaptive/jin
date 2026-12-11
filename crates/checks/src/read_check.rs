//! Reads one check table (a `[[check]]` table or an item of an inline `check = [...]`) into a `Check`.

use toml::de::DeTable;

use crate::as_bool::as_bool;
use crate::as_env::as_env;
use crate::as_limit::as_limit;
use crate::as_paths::as_paths;
use crate::as_string::as_string;
use crate::as_strings::as_strings;
use crate::default_idle_secs::DEFAULT_IDLE_SECS;
use crate::line_index::LineIndex;
use crate::read_cover::read_cover;
use crate::read_field::read_field;
use crate::read_fresh::read_fresh;
use crate::read_id::read_id;
use crate::read_kind::read_kind;
use crate::read_numbers::read_numbers;
use crate::read_platforms::read_platforms;
use read_caller_env::read_caller_env;
use crate::read_run::read_run;
use crate::read_starts::read_starts;
use crate::resolve_path::resolve_path;
use crate::runner_from_run::runner_from_run;
use crate::unknown_keys::unknown_keys;
use crate::value_error::ValueError;
use crate::{Check, CheckFile, Kind};

/// The fields a check may set: spec s4's in its order, then a measure's `numbers` (s15). The fix for an unknown
/// field lists them.
const FIELDS: &[&str] = &[
    "id", "run", "kind", "runner", "covers", "package", "also", "outside", "ignore", "env", "caller_env", "tools",
    "platforms", "level", "fresh", "flaky_ok", "limit", "idle", "parallel", "results", "broken_when", "numbers",
];

/// The check the table declares, or every problem in it. `at` is the byte offset of the table's start (the `[[`
/// of its header, or the `{` of an inline table), where a missing required field is reported; `lines` is the line
/// index of `file`'s text; `in_repo` says whether a repository-relative path is a file in the repository.
pub(crate) fn read_check(
    table: &DeTable<'_>,
    at: usize,
    file: &CheckFile,
    lines: &LineIndex<'_>,
    in_repo: &dyn Fn(&str) -> bool,
) -> Result<Check, Vec<ValueError>> {
    // Paths are written relative to the check file's folder.
    let dir = file.path.rsplit_once('/').map_or(".", |(folder, _)| folder);
    let mut errors = unknown_keys(table, FIELDS);
    for name in ["id", "run"] {
        if !table.contains_key(name) {
            errors.push(ValueError {
                at,
                what: format!("the check has no {name}"),
                fix: format!("add {name} = ..."),
            });
        }
    }
    let id = read_field(table, "id", &mut errors, |v, f| Ok((read_id(v, f)?, v.span().start)));
    let run = read_field(table, "run", &mut errors, |v, _| read_run(v, &file.text));
    let kind = read_field(table, "kind", &mut errors, read_kind).unwrap_or(Kind::Test);
    // Only checked here: Check carries no numbers, and CheckIndex::measure_numbers reads them for a caller.
    let kind_at = table.get("kind").map_or(at, |value| value.span().start);
    read_numbers(table, kind, kind_at, &mut errors);
    let runner = read_field(table, "runner", &mut errors, as_string)
        .or_else(|| run.as_deref().and_then(runner_from_run).map(str::to_string));
    if let (Kind::Test, None, false, Some(run_value)) =
        (kind, &runner, table.contains_key("runner"), run.as_ref().and(table.get("run")))
    {
        errors.push(ValueError {
            at: run_value.span().start,
            what: "the runner of this test check cannot be worked out from its command".to_string(),
            fix: "name the runner, or make the check a command".to_string(),
        });
    }
    let env = read_field(table, "env", &mut errors, as_env).unwrap_or_default();
    let check = Check {
        id: String::new(),
        file: file.path.clone(),
        line: 0,
        col: 0,
        run: Vec::new(),
        kind,
        runner,
        cover: read_cover(table, dir, &mut errors),
        starts: run.as_deref().and_then(|words| read_starts(words, dir, in_repo)),
        also: read_field(table, "also", &mut errors, |v, f| as_paths(v, f, dir, false, true, false)).unwrap_or_default(),
        outside: read_field(table, "outside", &mut errors, |v, f| as_paths(v, f, dir, true, false, false))
            .unwrap_or_default(),
        ignore: read_field(table, "ignore", &mut errors, |v, f| as_paths(v, f, dir, false, false, false))
            .unwrap_or_default(),
        caller_env: read_caller_env(table, &env, &mut errors),
        env,
        tools: read_field(table, "tools", &mut errors, as_strings).unwrap_or_default(),
        level: read_field(table, "level", &mut errors, as_string),
        limit_secs: read_field(table, "limit", &mut errors, as_limit),
        idle_secs: read_field(table, "idle", &mut errors, as_limit).unwrap_or(DEFAULT_IDLE_SECS),
        results: read_field(table, "results", &mut errors, |v, f| {
            resolve_path(dir, &as_string(v, f)?, false, v.span().start)
        }),
        broken_when: read_field(table, "broken_when", &mut errors, as_strings).unwrap_or_default(),
        platforms: read_platforms(table, &mut errors),
        fresh: read_fresh(table, kind, &mut errors),
        flaky_ok: read_field(table, "flaky_ok", &mut errors, as_bool).unwrap_or(false),
        parallel: read_field(table, "parallel", &mut errors, as_bool).unwrap_or(false),
    };
    // Without errors both required fields were read; with any, the check is dropped and its problems reported.
    let (Some((id, id_at)), Some(run), true) = (id, run, errors.is_empty()) else {
        return Err(errors);
    };
    let (line, col) = lines.line_col(id_at);
    Ok(Check { id, line, col, run, ..check })
}

#[path = "read_caller_env.rs"]
mod read_caller_env;
#[path = "run_token_name.rs"]
pub(crate) mod run_token_name;
#[path = "scratch_home_names.rs"]
mod scratch_home_names;
#[cfg(test)]
#[path = "read_check_defaults_tests.rs"]
mod read_check_defaults_tests;
#[cfg(test)]
#[path = "read_check_errors_tests.rs"]
mod read_check_errors_tests;
#[cfg(test)]
#[path = "read_check_tests.rs"]
mod read_check_tests;
