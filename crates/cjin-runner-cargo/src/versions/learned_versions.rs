use super::{cargo_versions::cargo_versions, RootAnswers};
use crate::Cargo;
use std::{collections::HashMap, path::Path};

impl Cargo<'_> {
    pub(crate) fn learned_versions(&self, root: &Path) -> Option<Vec<(String, String)>> {
        lookup(&self.versions.lock().unwrap_or_else(|e| e.into_inner()), root)
    }
}

fn lookup(memo: &HashMap<String, RootAnswers>, root: &Path) -> Option<Vec<(String, String)>> {
    let answers = memo.get(&cjin_cases::normal_path(&root.to_string_lossy()))?;
    cargo_versions(answers.rustc.as_ref()?.as_ref().ok()?, answers.cargo.as_ref()?.as_ref().ok()?)
}

#[cfg(test)]
#[path = "learned_versions_tests.rs"]
mod tests;
