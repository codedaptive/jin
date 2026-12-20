use super::{ask_ting::ask_ting, place_names::segment, Cargo, TestCase, TestKind};
use std::slice::from_ref;

impl Cargo<'_> {
    pub(super) fn place_one(&self, case: &TestCase) -> Result<Option<String>, String> {
        let Some(ting) = self.ting else { return Ok(None) };
        if self.ting_failed.get().is_some() {
            return Ok(None);
        }
        let TestKind::Cargo { root, .. } = &case.kind else { return Ok(None) };
        let Some(name) = segment(case, 1) else { return Ok(None) };
        let ours = |path: &str| path.ends_with(".rs") && self.built_from(case, path) == Some(true);
        let Some(mut found) = ask_ting(ting, from_ref(&name), true, from_ref(root), root, ours, &self.ting_failed) else {
            return Ok(None);
        };
        let Some(paths) = found.remove(&name) else { return Ok(None) };
        let Some(file) = self.choose(case, &paths.into_iter().collect(), false)? else { return Ok(None) };
        self.placed.lock().unwrap_or_else(|e| e.into_inner()).insert(case.id.clone(), file.clone());
        Ok(Some(file))
    }
}
