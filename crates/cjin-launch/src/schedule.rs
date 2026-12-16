//! Workers own their traces. Only the calling thread saves results, file run by file run, as each finishes.
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

type Attempt = Result<TestRun, RunError>;
type Job<'a> = Vec<&'a TestCase>;

/// An input change is local to its reader, even during an isolated retry.
fn stops(error: &RunError) -> bool {
    matches!(error, RunError::Fatal(_))
}

/// Runs `units` (each a file's tests, run together), `jobs` at once, a unit needing the workers to itself (one of
/// `exclusive`) alone. Before every launch, each one-at-a-time retry included, `ready` is asked whether the time the
/// run needs (`need`) is left; a no stops every worker before its next launch. `publish` gets each unit's attempts
/// (None for a test never launched) by the unit's place, as soon as that unit finished, whatever units before it are
/// still running (ruling 51); false from it stops the launches, while the units already under way finish and are
/// published too, so a failure for good loses no finished run. A unit never launched is never published. A run that
/// started programs not seen before has them learned (`learn`) and is run again, up to `rounds` times, by the same
/// worker before its result is handed on, so no other launch of that worker overlaps it. Returns how many runs were
/// started, each retry and relearning included, whatever became of them (ruling 88).
#[allow(clippy::too_many_arguments)]
pub(super) fn schedule(
    units: &[Job],
    jobs: usize,
    exclusive: &BTreeSet<String>,
    need: impl Fn(&[&TestCase]) -> Duration + Sync,
    ready: impl Fn(Duration) -> bool + Sync,
    run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    learn: impl Fn(&[&TestCase], &[String]) -> Result<(), String> + Sync,
    rounds: usize,
    mut publish: impl FnMut(usize, Vec<Option<Attempt>>) -> bool,
) -> usize {
    let started = std::sync::atomic::AtomicUsize::new(0);
    let run = |unit: &[&TestCase]| {
        started.fetch_add(1, Ordering::Relaxed);
        run(unit)
    };
    let alone = |job: &Job| jobs <= 1 || job.iter().any(|case| exclusive.contains(&case.id));
    let mut offset = 0;
    for group in units.chunk_by(|a, b| alone(a) == alone(b)) {
        let width = if alone(&group[0]) { 1 } else { jobs.min(group.len()) };
        let queue = Mutex::new(group.iter().enumerate());
        let stopped = AtomicBool::new(false);
        let stop = || stopped.store(true, Ordering::Release);
        let permit = |unit: &[&TestCase]| !stopped.load(Ordering::Acquire) && ready(need(unit));
        // The run of `unit`, learned and run again while it starts programs not seen before; None when no time was
        // left to run it again.
        let attempt = |unit: &[&TestCase]| -> Option<Result<Vec<TestRun>, RunError>> {
            let mut outcome = run(unit);
            for _ in 0..rounds {
                let Err(RunError::Learned(programs)) = &outcome else { break };
                if let Err(error) = learn(unit, programs) {
                    return Some(Err(RunError::Fatal(error)));
                }
                if !permit(unit) {
                    stop();
                    return None;
                }
                outcome = run(unit);
            }
            Some(outcome)
        };
        let complete = std::thread::scope(|scope| {
            let (send, receive) = mpsc::channel();
            for _ in 0..width {
                let (send, queue, attempt, permit, stop) = (send.clone(), &queue, &attempt, &permit, &stop);
                scope.spawn(move || loop {
                    let Some((index, unit)) = ({
                        let mut next = queue.lock().unwrap();
                        next.next().filter(|(_, unit)| if permit(unit) { true } else { stop(); false })
                    }) else { return };
                    let results: Vec<Option<Attempt>> = if unit.len() > 1 && !super::files::own_limits(unit[0]) && cjin_runner::test_limit(unit.len()).1 {
                        // The bound would stop this run before its own limit: its tests run one at a time, so each ends,
                        // or meets its own limit and is its error, before the bound can stop it (ruling 88).
                        let mut results: Vec<Option<Attempt>> = vec![None; unit.len()];
                        retry_alone(unit, &mut results, &permit, &stop, &attempt);
                        results
                    } else { match attempt(unit) {
                        None => Vec::new(),
                        Some(Ok(runs)) if runs.len() == unit.len() => runs.into_iter().map(|run| Some(Ok(run))).collect(),
                        Some(Err(RunError::Partial(kept))) if kept.len() == unit.len() => {
                            // Every failure the run reported is kept in its place before any retry is asked for, so a
                            // retry the bound turns down, or one that stops, loses none (ruling 73).
                            let mut results: Vec<Option<Attempt>> = kept.into_iter().map(|run| run.map(Ok)).collect();
                            retry_alone(unit, &mut results, &permit, &stop, &attempt);
                            results
                        }
                        Some(Err(RunError::Bounded { message, kept })) => {
                            stop();
                            bounded(unit, message, kept)
                        }
                        Some(Err(e)) if unit.len() == 1 || stops(&e) => vec![Some(Err(e))],
                        _ if unit.len() == 1 => vec![Some(Err(RunError::unknown(&unit[0].id)))],
                        // A crash, a local refusal or an incomplete report cannot certify any sibling.
                        _ => {
                            let mut results: Vec<Option<Attempt>> = vec![None; unit.len()];
                            retry_alone(unit, &mut results, &permit, &stop, &attempt);
                            results
                        }
                    } };
                    if results.iter().flatten().any(|r| r.as_ref().is_err_and(stops)) { stop(); }
                    if send.send((index, results)).is_err() { return; }
                });
            }
            drop(send);
            let mut published = 0;
            let mut failed = false;
            for (index, mut attempts) in receive {
                attempts.resize_with(group[index].len(), || None);
                published += 1;
                if !publish(offset + index, attempts) {
                    stop();
                    failed = true;
                }
            }
            !failed && published == group.len() && !stopped.load(Ordering::Acquire)
        });
        if !complete { break; }
        offset += group.len();
    }
    started.load(Ordering::Relaxed)
}

/// The attempts of `unit` when the invocation's bound stopped its run: what the run reported, in its place, and for
/// every other test the stop itself, so it is left to run on the next call (ruling 88).
fn bounded(unit: &[&TestCase], message: String, kept: Vec<Option<TestRun>>) -> Vec<Option<Attempt>> {
    let stopped = || Some(Err(RunError::Bounded { message: message.clone(), kept: Vec::new() }));
    (0..unit.len()).map(|at| match kept.get(at).cloned().flatten() {
        Some(run) => Some(Ok(run)),
        None => stopped(),
    }).collect()
}

/// Runs alone, in order, each test of `unit` that has no result in `results` yet, each launch asked of `permit`; the
/// first one turned down stops every worker, and one that stops the invocation ends the retries. A single-test run that
/// reports its test's failure as partial is that failure.
fn retry_alone(unit: &[&TestCase], results: &mut [Option<Attempt>], permit: &(dyn Fn(&[&TestCase]) -> bool + Sync), stop: &(dyn Fn() + Sync),
    attempt: &(dyn Fn(&[&TestCase]) -> Option<Result<Vec<TestRun>, RunError>> + Sync)) {
    for (at, case) in unit.iter().enumerate() {
        if results[at].is_some() {
            continue;
        }
        if !permit(std::slice::from_ref(case)) {
            stop();
            return;
        }
        let Some(outcome) = attempt(std::slice::from_ref(case)) else { return };
        let outcome = match outcome {
            Ok(mut runs) if runs.len() == 1 => Ok(runs.remove(0)),
            Err(RunError::Partial(mut kept)) if kept.len() == 1 => kept.remove(0).ok_or_else(|| RunError::unknown(&case.id)),
            Err(RunError::Bounded { message, mut kept }) => {
                let outcome = kept.pop().flatten().ok_or(RunError::Bounded { message, kept: Vec::new() });
                results[at] = Some(outcome);
                stop();
                return;
            }
            Ok(_) | Err(RunError::Partial(_)) => Err(RunError::unknown(&case.id)),
            Err(error) => Err(error),
        };
        let abort = outcome.as_ref().is_err_and(stops);
        results[at] = Some(outcome);
        if abort {
            return;
        }
    }
}
