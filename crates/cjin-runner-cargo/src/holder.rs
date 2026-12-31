use super::{Cargo, TestCase, TestKind};

impl Cargo<'_> {
    pub(super) fn holder(&self, case: &TestCase) -> Option<String> {
        let TestKind::Cargo { root, kind, .. } = &case.kind else { return None };
        if kind == "doc" { return None; }
        self.kept_place(root, &case.id).ok()?;
        let held = |id: &str| self.held.lock().unwrap_or_else(|e| e.into_inner()).get(id).cloned();
        held(&case.id).or_else(|| held(&self.current(case).ok()?.id))
    }
}
