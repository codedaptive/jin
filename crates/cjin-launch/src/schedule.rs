use super::{stops, Attempt};
use super::bounded_attempts::bounded;
use super::retry_alone::retry_alone;
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

type Job<'a> = Vec<&'a TestCase>;

#[allow(clippy::too_many_arguments)]
pub(super) fn schedule(
    units: &[Job],
    jobs: usize,
    exclusive: &BTreeSet<String>,
    need: impl Fn(&[&TestCase]) -> Duration + Sync,
    ready: impl Fn(Duration) -> bool + Sync,
    stopped: impl Fn() -> bool + Sync,
    run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    learn: impl Fn(&[&TestCase], &[String]) + Sync,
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
        let halted = AtomicBool::new(false);
        let stop = || halted.store(true, Ordering::Release);
        let permit = |unit: &[&TestCase]| !halted.load(Ordering::Acquire) && !stopped() && ready(need(unit));
        let attempt = |unit: &[&TestCase]| -> Option<Result<Vec<TestRun>, RunError>> {
            let mut outcome = run(unit);
            for _ in 0..rounds {
                let Err(RunError::Learned(programs)) = &outcome else { break };
                learn(unit, programs);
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
                    let results: Vec<Option<Attempt>> = match attempt(unit) {
                        None => Vec::new(),
                        Some(Ok(runs)) if runs.len() == unit.len() => runs.into_iter().map(|run| Some(Ok(run))).collect(),
                        Some(Err(RunError::Partial(kept))) if kept.len() == unit.len() => {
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
                        _ => {
                            let mut results: Vec<Option<Attempt>> = vec![None; unit.len()];
                            retry_alone(unit, &mut results, &permit, &stop, &attempt);
                            results
                        }
                    };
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
            !failed && published == group.len() && !halted.load(Ordering::Acquire)
        });
        if !complete { break; }
        offset += group.len();
    }
    started.load(Ordering::Relaxed)
}
