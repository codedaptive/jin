use super::TestRun;

pub(super) fn member_run(run: &TestRun, members: usize) -> TestRun {
    let (duration_ms, file_duration_ms) = match members {
        1 => (run.duration_ms, run.file_duration_ms),
        _ => (None, run.duration_ms),
    };
    TestRun { duration_ms, file_duration_ms, ..run.clone() }
}

#[cfg(test)]
#[path = "member_run_tests.rs"]
mod tests;
