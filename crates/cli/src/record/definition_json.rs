//! definition_json: a check's definition as a receipt holds it (spec s7 `check`).
use checks::{kind_word, measure_numbers, Check, CheckFile, Cover};
use serde_json::{json, Value};

/// One object holding every field of `check` as declared except `idle_secs` and `flaky_ok`, which stay out of the
/// definition (spec s4: they change when a run is stopped or how a verdict is counted, not what a finished run
/// proves), under the check's field names: `id`, `file`, `run`, `kind` (its word), `runner`, `level`, `cover`,
/// `starts`, `also`, `outside`, `ignore`, `env`, `tools`, `limit_secs`, `results`, `broken_when`, `platforms`,
/// `fresh` and `parallel`; and `numbers`, which `check` does not hold. An absent value is `null`. `cover` is
/// `"repository"`, the list of paths, or `{"package": <name or null>}`.
/// `numbers` is the measure's declared numbers with their limits, each `{"name", "min", "max"}` (a missing limit
/// `null`), read from `files`, the check files `check` was read from, as `receipts::check_definition_hash_with` reads
/// them; empty when `check` is not a measure. They are in file order (the hash sorts them by name), and a limit of
/// -0.0 is written 0.0, as the hash takes it. The line and column of the check's `id` are not part of it: moving a
/// check down the file is no change to it.
pub fn definition_json(check: &Check, files: &[CheckFile]) -> Value {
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
        "numbers": numbers_json(check, files),
    })
}

fn numbers_json(check: &Check, files: &[CheckFile]) -> Value {
    // Adding +0.0 turns -0.0 into +0.0, as the definition hash does, so the stored text and the hash agree.
    let numbers: Vec<Value> = measure_numbers(files, check)
        .into_iter()
        .map(|number| {
            json!({ "name": number.name, "min": number.min.map(|min| min + 0.0), "max": number.max.map(|max| max + 0.0) })
        })
        .collect();
    Value::Array(numbers)
}

fn cover_json(cover: &Cover) -> Value {
    match cover {
        Cover::Repository => json!("repository"),
        Cover::Paths(paths) => json!(paths),
        Cover::Package(package) => json!({ "package": package }),
    }
}
