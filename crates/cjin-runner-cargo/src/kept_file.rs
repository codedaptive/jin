use super::{Cargo, TestCase, TestKind, kept_places::{KEY, PLACE}};

impl Cargo<'_> {
    pub(super) fn kept_file(&self, case: &TestCase) -> Result<Option<String>, String> {
        let TestKind::Cargo { root, kind, .. } = &case.kind else { return Ok(None) };
        if kind == "doc" {
            return self.stored_file(case);
        }
        Ok(self.placement(root, &case.id)?.or_else(|| {
            let store = self.reads?;
            let unit = Self::placements_unit(root);
            self.store.build_reads(store, &unit, KEY)?.into_iter()
                .filter(|key| key.kind == KEY)
                .find_map(|key| {
                    self.store.build_reads(store, &unit, &key.name)?.into_iter()
                        .find(|row| row.kind == PLACE && row.name == case.id)
                })
                .filter(|row| self.ctx.tracked.contains(&row.hash))
                .map(|row| row.hash)
        }).filter(|file| !file.ends_with('/')))
    }
}
