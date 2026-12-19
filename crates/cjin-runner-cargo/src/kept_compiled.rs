use super::{compiled_unit::compiled_unit, Cargo};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn kept_compiled(&self, root: &str, harness: &str) -> Option<(BTreeSet<String>, Option<String>)> {
        let rows = self.store.build_reads(self.reads?, &compiled_unit(root), harness)?;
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
