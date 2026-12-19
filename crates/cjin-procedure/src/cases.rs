use crate::prove::Run;
use crate::select::Selection;
use cjin_cases::TestCase;
use cjin_report::Report;
use std::collections::BTreeSet;

pub(crate) use crate::file_kind::FileKind;
pub(crate) use crate::id_path::id_path;
pub(crate) use crate::listed::Listed;
pub(crate) use crate::listing_fault::listing_fault;
pub(crate) use crate::targets::targets;

impl Run<'_> {
    pub(crate) fn cases(&mut self, id: &str, level: &str, picked: &Selection, report: &mut Report)
        -> Result<(Vec<(TestCase, Vec<String>)>, Vec<(TestCase, Vec<String>)>), String> {
        let mut out = Vec::new();
        let mut seen = BTreeSet::new();
        let mut doubtful = Vec::new();
        for listed in self.listed.values().flatten() {
            let belongs = match listed.kind {
                FileKind::Declared => self.scope.owns(id, level, &listed.file),
                FileKind::Product => self.scope.owns_product(id, level, &listed.file),
                FileKind::Target => self.scope.owns(id, level, listed.holder.as_deref().unwrap_or(&listed.file)),
                FileKind::Undeclared => self.scope.runs_undeclared(id, level, &listed.file),
                FileKind::Untold => false,
            };
            if !belongs || !seen.insert(listed.case.id.clone()) {
                continue;
            }
            let mut why: Vec<String> = picked.all.iter().cloned().collect();
            why.extend(picked.files.get(&listed.file).into_iter().flatten().cloned());
            why.extend(picked.ids.get(&listed.case.id).into_iter().flatten().cloned());
            if listed.file.ends_with('/') {
                why.extend(self.target_reached(id, level, &listed.case, &listed.file, picked));
            }
            if !why.is_empty() {
                why.dedup();
                out.push((listed.clone(), why));
            } else if let Some(why) = picked.uncertain.get(&listed.file) {
                doubtful.push((listed.clone(), why.clone()));
            }
        }
        for (listed, _) in out.iter().chain(&doubtful) {
            if listed.kind == FileKind::Undeclared && self.named.insert(listed.file.clone()) {
                report.findings.push(self.scope.level_line(self.world.top, &listed.file, &self.world.config.levels));
            }
        }
        let lowest = self.world.config.levels.first().cloned().unwrap_or_default();
        let selected: BTreeSet<String> = out.iter().chain(&doubtful).filter(|(l, _)| l.kind == FileKind::Product).map(|(l, _)| l.file.clone()).collect();
        for file in selected {
            let count = self.listed.values().flatten().filter(|l| l.file == file && l.kind == FileKind::Product).count();
            if self.product.insert(file.clone()) {
                report.findings.push(format!(
                    "{file} holds {count} tests inside product code; they run as {lowest} tests of the file. Cost: an edit to a test \
                     changes the product file, so every result that reaches it goes stale. Fix: move the test bodies to a sibling \
                     test file that declares its level (in Rust, `#[cfg(test)] mod tests;` with the bodies in tests.rs, which keeps \
                     access to private items)."
                ));
            }
        }
        let strip = |list: Vec<(Listed, Vec<String>)>| list.into_iter().map(|(listed, why)| (listed.case, why)).collect();
        Ok((strip(out), strip(doubtful)))
    }
}
