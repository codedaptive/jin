//! Workers own their traces. Only the calling thread publishes results, in plan order.
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{mpsc, Mutex};

type Attempt = Result<TestRun, RunError>;
type Job<'a> = Vec<&'a TestCase>;

/// An input change is local to its reader, even during an isolated retry.
fn stops(error: &RunError) -> bool {
    matches!(error, RunError::Fatal(_))
}

/// Drain the pool before a nested build. Check the wall before every launch, including retries.
pub(super) fn schedule(
    units: &[Job],
    jobs: usize,
    exclusive: &BTreeSet<String>,
    ready: impl FnMut() -> bool + Send,
    run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    mut publish: impl FnMut(usize, Option<Attempt>) -> bool,
) {
    let alone = |job: &Job| jobs <= 1 || job.iter().any(|case| exclusive.contains(&case.id));
    let mut offset = 0;
    let ready = Mutex::new(ready);
    for group in units.chunk_by(|a, b| alone(a) == alone(b)) {
        let width = if alone(&group[0]) { 1 } else { jobs.min(group.len()) };
        let queue = Mutex::new(group.iter().enumerate());
        let stopped = std::sync::atomic::AtomicBool::new(false);
        let stop = || stopped.store(true, std::sync::atomic::Ordering::Release);
        let permit = || !stopped.load(std::sync::atomic::Ordering::Acquire) && ready.lock().unwrap()();
        let complete = std::thread::scope(|scope| {
            let (send, receive) = mpsc::channel();
            for _ in 0..width {
                let (send, queue, run, permit, stop) = (send.clone(), &queue, &run, &permit, &stop);
                scope.spawn(move || loop {
                    let Some((index, unit)) = ({
                        let mut next = queue.lock().unwrap();
                        next.next().filter(|_| { if permit() { true } else { stop(); false } })
                    }) else { return };
                    let results = match run(unit) {
                        Ok(runs) if runs.len() == unit.len() => runs.into_iter().map(Ok).collect(),
                        Err(e) if unit.len() == 1 || stops(&e) => vec![Err(e)],
                        _ if unit.len() == 1 => vec![Err(RunError::unknown(&unit[0].id))],
                        // A crash, a local refusal or an incomplete report cannot certify any sibling.
                        _ => {
                            let mut isolated = Vec::new();
                            for case in unit {
                                if !permit() { stop(); break; }
                                let attempt = run(&[case]).and_then(|mut runs| {
                                    if runs.len() == 1 { Ok(runs.remove(0)) } else { Err(RunError::unknown(&case.id)) }
                                });
                                let abort = attempt.as_ref().is_err_and(stops);
                                isolated.push(attempt);
                                if abort { break; }
                            }
                            isolated
                        }
                    };
                    if results.iter().any(|r| r.as_ref().is_err_and(stops)) { stop(); }
                    if send.send((index, results)).is_err() { return; }
                });
            }
            drop(send);
            let mut done = BTreeMap::new();
            let mut next = 0;
            for (index, results) in receive {
                done.insert(index, results);
                while let Some(results) = done.remove(&next) {
                    // The wall may interrupt isolated retries while a later file already finished.
                    // Leave gaps pending without losing those completed observations.
                    let mut attempts = results.into_iter();
                    for _ in &group[next] {
                        if !publish(offset, attempts.next()) { stop(); return false; }
                        offset += 1;
                    }
                    next += 1;
                }
            }
            next == group.len() && !stopped.load(std::sync::atomic::Ordering::Acquire)
        });
        if !complete { return; }
    }
}
