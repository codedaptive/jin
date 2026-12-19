use super::{compiled_unit::compiled_unit, Cargo};
use std::collections::BTreeSet;

impl Cargo<'_> {
    pub(super) fn kept_compiled(&self, root: &str, harness: &str) -> Option<(BTreeSet<String>, Option<String>)> {
        let mut rows = self.store.build_reads(self.reads?, &compiled_unit(root), harness)?;
        let mut files = BTreeSet::new();
        let mut source = None;
        for row in &mut rows {
            match row.kind.as_str() {
                "compiled" => {
                    files.insert(row.name.clone());
                    row.kind = super::WT.into();
                }
                "source" => source = Some(row.name.clone()),
                _ => {}
            }
        }
        self.ctx.evaluator.forget();
        if !cjin_runner::rows_current(self.ctx.evaluator, rows.iter().filter(|r| r.kind != "source")) {
            return None;
        }
        Some((files, source))
    }
}
