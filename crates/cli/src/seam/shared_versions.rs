//! shared_versions: one check's tool versions answered for every check that would be asked them the same way.
use checks::Check;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Everything of a check that `runners::tool_versions` reads to ask its tools: the kind and runner (which runner's
/// probes), the `run` words and the check file's folder (the probes' command and folder), the `env` the probes run
/// with, and the declared `tools`. `Kind` has no order, so it is keyed by its name.
type VersionsKey = (String, Option<String>, Vec<String>, PathBuf, BTreeMap<String, String>, Vec<String>);

/// `versions`, asked once per distinct `VersionsKey`: a later check with the same key is answered from memory, so a
/// `ccjin status` over many checks of one command starts its version probes once. Checks that differ in any other
/// field (id, level, cover) share the answer; the root the probes run under is fixed by the caller's `versions`.
pub(crate) fn shared_versions<'a>(
    versions: &'a dyn Fn(&Check) -> BTreeMap<String, String>,
) -> impl Fn(&Check) -> BTreeMap<String, String> + 'a {
    let known = RefCell::new(BTreeMap::<VersionsKey, BTreeMap<String, String>>::new());
    move |check| {
        let key = (
            format!("{:?}", check.kind),
            check.runner.clone(),
            check.run.clone(),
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
