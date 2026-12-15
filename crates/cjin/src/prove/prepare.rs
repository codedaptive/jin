//! Prepare the batch before the tests run.

/// Gives the batch the files whose cases ran apart last time, the files set to run one case per process, and each
/// cargo test's source file; returns how many of the planned tests fit this invocation.
pub(super) fn prefix(batch: &mut cjin_batch::Batch, cargo: &cjin_runner_cargo::Cargo,
    ctx: &crate::context::Context, plan: &mut cjin_plan::Plan) -> Result<usize, String> {
    batch.candidates = std::mem::take(&mut plan.candidates);
    batch.per_case.extend(ctx.config.feedback.per_case.iter().cloned());
    for (case, _) in &plan.to_run {
        if matches!(case.kind, cjin_cases::TestKind::Cargo { .. }) {
            batch.files.insert(case.id.clone(), cargo.test_file(case)?);
        }
    }
    Ok(cjin_limits::fitting(&plan.estimate_ms))
}
