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
/// `ccjin status` over many checks of one program starts its version probes once, whatever arguments each passes.
/// Checks that differ in any other field (id, level, cover, the `run` words no probe reads) share the answer; the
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

/// The `run` words a check's version probes read. A `Test` check run by `pytest` whose program is not a Python
/// interpreter: all of them, which covers the launcher words up to the pytest word that pytest's version probe and
/// launcher check read. Any other check, a pytest one started by `python…` included (its probe asks the program
/// `-m pytest --version` and reads no other word): the program, since the probes run or name only it, and the next
/// word when it is a rustup selector (`+<toolchain>`, more than the bare `+`), which the probe keeps before
/// `--version`.
fn probed_words(check: &Check) -> Vec<String> {
    let program = check.run.first().map_or("", |word| program_base_name(word));
    if matches!(check.kind, Kind::Test) && check.runner.as_deref() == Some("pytest") && !program.starts_with("python") {
        return check.run.clone();
    }
    let selector = check.run.get(1).filter(|word| word.len() > 1 && word.starts_with('+'));
    check.run.iter().take(1).chain(selector).cloned().collect()
}
