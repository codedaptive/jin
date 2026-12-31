use super::{built_from_unit::built_from_unit, Cargo, Row};

impl Cargo<'_> {
    pub(super) fn keep_built_from(&self, root: &str, harness: &str, rows: &[Row]) {
        if let Some(store) = self.reads {
            self.store.save_build_reads(store, &built_from_unit(root), harness, rows);
        }
    }
}
