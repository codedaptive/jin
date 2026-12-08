//! shared_versions: one check's tool versions answered for every check that would be asked them the same way.
use checks::{program_base_name, Check, Kind};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Everything of a check that `runners::tool_versions` reads to ask its tools: the kind and runner (which runner's
/// probes), the `run` words the probes read (`probed_words`) and the check file's folder (the probes' command and
/// folder), the `env` the probes run with (it carries the check's `RUSTC`), and the declared `tools`. `Kind` has no
/// order, so it is keyed by its name.
type VersionsKey = (String, Option<String>, Vec<String>, PathBuf, BTreeMap<String, String>, Vec<String>);

/// `versions`, asked once per distinct `VersionsKey`: a later check with the same key is answered from memory, so a
/// `ccjin status` over many checks of one program starts its version probes once when they differ only in words
/// `probed_words` drops.
/// The key keeps the `run` words `probed_words` returns, so checks that differ only in other words (and in id, level,
/// cover) share one answer; a pytest run not started by python keeps all its words, so its arguments split it. The
/// root the probes run under is fixed by the caller's `versions`.
pub(crate) fn shared_versions<'a>(
    versions: &'a dyn Fn(&Check) -> BTreeMap<String, String>,
) -> impl Fn(&Check) -> BTreeMap<String, String> + 'a {
    let known = RefCell::new(BTreeMap::<VersionsKey, BTreeMap<String, String>>::new());
    move |check| {
        let key = (
            format!("{:?}", check.kind),
            check.runner.clone(),
            probed_words(check),
            Path::new(&check.file).parent().unwrap_or(Path::new("")).to_path_buf(),
            check.env.clone(),
            check.tools.clone(),
        );
        if let Some(answer) = known.borrow().get(&key) {
            return answer.clone();
        }
        let answer = versions(check);
        known.borrow_mut().insert(key, answer.clone());
        answer
    }
}

/// The `run` words a check's version probes read, so two checks share an answer only when every word a probe or its
/// probe plan reads is the same. A `Test` check run by `vitest` whose program is `node`: the words through the last
/// one named `vitest`, else all of them. The probe asks node the script word it starts, which
/// `crates/runners/src/vitest/vitest_probe_form.rs` finds with the runners' `tool_at` (node the one launcher), so the
/// options before the script decide which word it is; that word is never after the last `vitest` word, and a word
/// kept past it only splits the answer, never shares a wrong one. A `Test` check run by `pytest` whose program is
/// `python…`: the words through the last one named `pytest`, else all of them, since
/// `crates/runners/src/pytest/pytest_probe_plan.rs` reads the words before the pytest word to tell `python -m pytest`
/// (asked) from `python -m poetry run pytest` (unreadable); one with any other program: all of them, which covers the
/// launcher words up to the pytest word that the probe and its plan read. Any other check: the program, since the
/// probes run or name only it, and the next word when it is a rustup selector (`+<toolchain>`, more than the bare
/// `+`), which the probe keeps before `--version`.
fn probed_words(check: &Check) -> Vec<String> {
    let program = check.run.first().map_or("", |word| program_base_name(word));
    match (&check.kind, check.runner.as_deref()) {
        (Kind::Test, Some("vitest")) if program == "node" => through_last(&check.run, "vitest"),
        (Kind::Test, Some("pytest")) if program.starts_with("python") => through_last(&check.run, "pytest"),
        (Kind::Test, Some("pytest")) => check.run.clone(),
        _ => {
            let selector = check.run.get(1).filter(|word| word.len() > 1 && word.starts_with('+'));
            check.run.iter().take(1).chain(selector).cloned().collect()
        }
    }
}

/// `run` through its last word whose base name is `name`; all of `run` when no word has it.
fn through_last(run: &[String], name: &str) -> Vec<String> {
    let end = run.iter().rposition(|word| program_base_name(word) == name).map_or(run.len(), |at| at + 1);
    run[..end].to_vec()
}
