use super::super::{dep_gap::DepGap, dep_info, dep_rows, inputs_not_known::inputs_not_known, Cargo, DepRows};
use cjin_rows::Row;
use cjin_runner::{MetFault, StepFault};
use std::collections::BTreeSet;
use std::path::Path;

impl Cargo<'_> {
    pub(super) fn untraced_inputs(&self, image: &Path, workspace: &Path, target: &Path, explained: bool, gaps: &mut BTreeSet<String>)
        -> Result<Vec<Row>, StepFault> {
        if !explained {
            gaps.insert(format!("no compiler trace for {} while building {}.", image.display(), workspace.display()));
        }
        match dep_rows(&dep_info(image), workspace, target, self.ctx.evaluator, self.ctx.tracked) {
            DepRows::Read(rows) => Ok(rows),
            DepRows::Unknown(gap) => {
                let why = match gap {
                    DepGap::Absent(_) => "no compiler trace and no dependency file",
                    DepGap::Unreadable(_) => "no compiler trace and an unreadable dependency file",
                };
                gaps.insert(inputs_not_known(&[image], why));
                cjin_execution::widest_cover(&self.ctx)
                    .map_err(|(fault, cause)| StepFault::Tool(MetFault { fault, cause, met: std::time::Instant::now() }))
            }
        }
    }
}

#[cfg(test)]
#[path = "untraced_inputs_tests.rs"]
mod tests;
