use super::super::{dep_info, inputs_not_known::inputs_not_known, rows_from_dep_info, Cargo};
use cjin_rows::Row;
use std::collections::BTreeSet;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn untraced_inputs(&self, image: &Path, workspace: &Path, target: &Path, explained: bool, gaps: &mut BTreeSet<String>)
        -> Result<Vec<Row>, String> {
        if !explained {
            gaps.insert(format!("no compiler trace for {} while building {}.", image.display(), workspace.display()));
        }
        for info in dep_info(image) {
            if let Some(rows) = rows_from_dep_info(&info, workspace, target, self.ctx.evaluator, self.ctx.tracked)? {
                return Ok(rows);
            }
        }
        gaps.insert(inputs_not_known(&[image], "no compiler trace and no dependency file"));
        Ok(cjin_execution::widest_cover(&self.ctx))
    }
}
