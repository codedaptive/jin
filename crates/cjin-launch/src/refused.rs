use crate::{left_out_path::left_out_path, Launch};
use cjin_runner::{Ending, RunError, TestRun};

pub(super) fn refused(launch: &Launch, outcome: Result<Vec<TestRun>, RunError>) -> Result<Vec<TestRun>, RunError> {
    if launch.left_out.is_empty() && launch.left_out_folders.is_empty() {
        return outcome;
    }
    let read = match &outcome {
        Err(RunError { ending: Ending::Pending { reads, unkept: None, .. }, kept, faults, .. })
            if faults.is_empty() && kept.iter().all(Option::is_none) =>
                left_out_path(launch, reads).map(|path| (path, std::time::Instant::now())),
        Err(RunError { ending: Ending::Partial | Ending::Unfinished { .. }, kept, .. }) =>
            kept.iter().flatten().filter_map(|run| {
                let members = run.group.iter().flat_map(|(_, _, members)| members);
                left_out_path(launch, run.rows.iter().chain(members)).map(|path| (path, run.ended_monotonic))
            }).min_by_key(|&(_, at)| at),
        _ => None,
    };
    match read {
        Some((path, at)) => Err(RunError::from(Ending::LeftOut(path.clone(), at))),
        None => outcome,
    }
}
