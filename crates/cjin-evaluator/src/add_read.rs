use super::{has_tracked::has_tracked, is_noise::is_noise, resolved::resolved, Evaluator};
use cjin_rows::{is_build_output, ReadRows, RowSource};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

impl Evaluator {
    pub(super) fn add_read(
        &self,
        out: &mut ReadRows,
        kind: &'static str,
        read: Result<PathBuf, PathBuf>,
        temp: &Path,
        owned: &BTreeSet<PathBuf>,
        tracked: &BTreeSet<String>,
    ) {
        let unresolved = read.is_err();
        let read = read.unwrap_or_else(|partial| partial);
        let declared = self.declared_outside(&read);
        if declared {
            out.rows.extend(self.folder_rows(&read));
        }
        if !declared && (self.private(&read) || is_noise(&read, temp, || resolved(&self.real_top, &self.top))) {
            return;
        }
        let real_top = resolved(&self.real_top, &self.top);
        let output = !declared && self.is_output(&read, owned, tracked);
        match read.strip_prefix(real_top) {
            Ok(rel) => {
                let rel = rel.to_string_lossy().replace('\\', "/");
                if skipped(&rel, declared, tracked) {
                    return;
                }
                if output {
                    out.outputs.insert(rel);
                } else {
                    self.add_inside_read(out, kind, rel, unresolved, declared, tracked);
                }
            }
            Err(_) if declared => out.rows.extend(self.outside_row(&read, unresolved)),
            Err(_) => {}
        }
    }
}

fn skipped(rel: &str, declared: bool, tracked: &BTreeSet<String>) -> bool {
    rel.is_empty() || !declared && !has_tracked(rel, tracked) && is_build_output(rel, tracked)
}
