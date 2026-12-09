//! shared_versions: one check's tool versions answered for every check that would be asked them the same way.
use checks::Check;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Everything of a check that `runners::tool_versions` reads to ask its tools: the kind and runner (which runner's
/// probes), the leading `run` words the probes and the runner's probe plan read (`runners::probed_words`) and the
/// check file's folder (the probes' command and folder), the `env` the probes run with (it carries the check's
/// `RUSTC`), and the declared `tools`. `Kind` has no order, so it is keyed by its name.
type VersionsKey = (String, Option<String>, Vec<String>, PathBuf, BTreeMap<String, String>, Vec<String>);

/// `versions`, asked once per distinct `VersionsKey`: a later check with the same key is answered from memory, so a
/// `ccjin status` over many checks of one program starts its version probes once. The key's words are
/// `runners::probed_words`: for a pytest check the words through the pytest word the run starts (`python3 -m pytest`,
/// `poetry run pytest`), else the program alone; for a vitest check whose program is node, the words through the
/// vitest script node starts, else all of node's words; for a cargo check, the program and the `+<toolchain>`
/// selector the cargo probe keeps; for any other check, the program alone. Checks that differ only in later words
/// (and in id, level, cover) share one answer. The root the probes run under is fixed by the caller's `versions`.
pub(crate) fn shared_versions<'a>(
    versions: &'a dyn Fn(&Check) -> BTreeMap<String, String>,
) -> impl Fn(&Check) -> BTreeMap<String, String> + 'a {
    let known = RefCell::new(BTreeMap::<VersionsKey, BTreeMap<String, String>>::new());
    move |check| {
        let key = (
            format!("{:?}", check.kind),
            check.runner.clone(),
            runners::probed_words(check),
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
