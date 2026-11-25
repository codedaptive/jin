//! definition_json: a check's definition as a receipt holds it (spec s7 `check`).
use checks::{kind_word, Check, Cover};
use serde_json::{json, Value};

/// One object holding every field of `check` as declared but `signed`, under the check's field names: `id`, `file`, `run`,
/// `kind` (its word), `runner`, `level`, `cover`, `starts`, `also`, `outside`, `ignore`, `env`, `tools`,
/// `limit_secs`, `results`, `broken_when`, `platforms`, `fresh` and `parallel`. An absent value is `null`. `cover`
/// is `"repository"`, the list of paths, or `{"package": <name or null>}`. The line and column of the check's `id`
/// are not part of it: moving a check down the file is no change to it. `signed` is left out because a
/// receipt's signature is made by its build (`receipts::sign`), not read from the check.
pub fn definition_json(check: &Check) -> Value {
    json!({
        "id": check.id,
        "file": check.file,
        "run": check.run,
        "kind": kind_word(check.kind),
        "runner": check.runner,
        "level": check.level,
        "cover": cover_json(&check.cover),
        "starts": check.starts,
        "also": check.also,
        "outside": check.outside,
        "ignore": check.ignore,
        "env": check.env,
        "tools": check.tools,
        "limit_secs": check.limit_secs,
        "results": check.results,
        "broken_when": check.broken_when,
        "platforms": check.platforms,
        "fresh": check.fresh,
        "parallel": check.parallel,
    })
}

fn cover_json(cover: &Cover) -> Value {
    match cover {
        Cover::Repository => json!("repository"),
        Cover::Paths(paths) => json!(paths),
        Cover::Package(package) => json!({ "package": package }),
    }
}
