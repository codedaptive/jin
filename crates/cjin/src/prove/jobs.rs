//! Choose the recording width once per invocation.

/// Recording defaults to one worker and accepts requests up to every available core.
pub(super) fn jobs(record: bool) -> Result<usize, String> {
    if !record {
        return Ok(1);
    }
    match std::env::var_os("CJIN_RECORD_JOBS") {
        None => Ok(1),
        Some(value) => value.to_str().and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .map(|n| n.min(std::thread::available_parallelism().map_or(1, usize::from)))
            .ok_or_else(|| "4:CJIN_RECORD_JOBS must be a positive integer.".into()),
    }
}

/// Resolve the runner's files before choosing the recording prefix.
pub(super) fn prefix(batch: &mut cjin_batch::Batch, cargo: &cjin_runner_cargo::Cargo,
    ctx: &crate::context::Context, plan: &mut cjin_plan::Plan, record: bool, jobs: usize) -> Result<usize, String> {
    batch.candidates = std::mem::take(&mut plan.candidates);
    batch.per_case.extend(ctx.config.feedback.per_case.iter().cloned());
    for (case, _) in &plan.to_run {
        if matches!(case.kind, cjin_cases::TestKind::Cargo { .. }) {
            batch.files.insert(case.id.clone(), cargo.test_file(case)?);
        }
    }
    Ok(if record {
        batch.recording_prefix(&mut plan.to_run, &mut plan.estimate_ms, jobs)
    } else {
        cjin_limits::fitting(&plan.estimate_ms)
    })
}
