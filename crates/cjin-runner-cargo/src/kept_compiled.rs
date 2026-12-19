use super::{compiled_unit::compiled_unit, Cargo};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn kept_compiled(&self, root: &str, harness: &str) -> Option<(BTreeSet<String>, Option<String>)> {
        let store = self.reads?;
        let reads = self.store.build_reads(store, &super::built_from_unit::built_from_unit(root), harness)?;
        if !cjin_runner::rows_current(self.ctx.evaluator, &reads) {
            return None;
        }
        let rows = self.store.build_reads(store, &compiled_unit(root), harness)?;
        let mut files = BTreeSet::new();
        let mut source = None;
        for row in rows {
            match row.kind.as_str() {
                "compiled" => { files.insert(row.name); }
                "source" => source = Some(row.name),
                _ => {}
            }
        }
        Some((files, source))
    }
}
