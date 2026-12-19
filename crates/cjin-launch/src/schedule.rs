use crate::run_unit::run_unit;
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::Duration;

type Attempt = Result<TestRun, RunError>;
type Job<'a> = Vec<&'a TestCase>;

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
    mut publish: impl FnMut(usize, Vec<(usize, Option<Attempt>)>) -> bool,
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
        let attempt = |unit: &[&TestCase]| -> Option<Result<Vec<TestRun>, RunError>> {
            let mut outcome = run(unit);
            for _ in 0..rounds {
                let Err(RunError::Learned(programs)) = &outcome else { break };
                if let Err(error) = learn(unit, programs) {
                    return Some(Err(RunError::Fatal(error)));
                }
                if !permit(unit) { return None; }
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
                        let Ok(mut next) = queue.lock() else { stop(); return };
                        next.next().filter(|(_, unit)| if permit(unit) { true } else { stop(); false })
                    }) else { return };
                    let submit = |batch, done| {
                        let (reply, answer) = mpsc::channel();
                        send.send((index, batch, done, reply)).is_ok() && answer.recv().unwrap_or(false)
                    };
                    let pending = run_unit(unit, permit, stop, attempt, |batch| submit(batch, false));
                    if !submit(pending, true) { return; }
                });
            }
            drop(send);
            let mut published = 0;
            for (index, batch, done, reply) in receive {
                let proceed = batch.is_empty() || publish(offset + index, batch);
                if !proceed { stop(); }
                if done { published += 1; }
                let _ = reply.send(proceed);
            }
            published == group.len() && !stopped.load(Ordering::Acquire)
        });
        if !complete { break; }
        offset += group.len();
    }
    started.load(Ordering::Relaxed)
}
