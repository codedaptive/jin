use super::{Cargo, TestCase, TestKind};

impl Cargo<'_> {
    pub(super) fn stored_file(&self, case: &TestCase) -> Result<Option<String>, String> {
        let TestKind::Cargo { root, kind, name, .. } = &case.kind else { return Ok(None) };
        if kind == "doc" {
            let path = name.split(" - ").next().unwrap_or_default().replace('\\', "/");
            return Ok([cjin_cases::path_join(root, &path), path].into_iter()
                .find(|file| self.ctx.tracked.contains(file)));
        }
        Ok(self.placement(root, &case.id)?
            .or_else(|| self.held.lock().unwrap_or_else(|e| e.into_inner()).get(&case.id).cloned())
            .filter(|file| !file.ends_with('/')))
    }
}
