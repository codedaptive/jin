use cjin_runner::{BuildRecords, RunError, TestRun};

pub(super) fn attach_build_records(mut result: Result<Vec<TestRun>, RunError>, mut prebuilt: BuildRecords, runtime: BuildRecords)
    -> Result<Vec<TestRun>, RunError> {
    let owner = match &mut result {
        Ok(runs) => runs.iter_mut().find(|run| run.untracked.is_empty()),
        Err(error) => error.kept.iter_mut().flatten().find(|run| run.untracked.is_empty()),
    };
    if let Some(run) = owner {
        prebuilt.reads.extend(runtime.reads);
        prebuilt.writes.extend(runtime.writes);
        run.build_records = prebuilt;
    }
    result
}

#[cfg(test)]
#[path = "attach_build_records_tests.rs"]
mod tests;
