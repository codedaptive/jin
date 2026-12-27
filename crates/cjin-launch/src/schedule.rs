#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;

use crate::{launch_stop::launch_stop, run_unit::run_unit, stop_met::StopMet, Ready};
use cjin_cases::TestCase;
use cjin_runner::{Ending, MetFault, RunError, StopKind, TestRun};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex};
use std::time::{Duration, Instant};

type Attempt = Result<TestRun, RunError>;
type Job<'a> = Vec<&'a TestCase>;

#[allow(clippy::too_many_arguments)]
pub(super) fn schedule(
    units: &[Job],
    jobs: usize,
    exclusive: &BTreeSet<String>,
    need: impl Fn(&[&TestCase]) -> Duration + Sync,
    ready: impl Fn(Duration) -> Ready + Sync,
    deadline: Option<Instant>,
    told: impl Fn() -> Option<Instant> + Sync,
    shut: impl Fn() -> bool + Sync,
    met: &StopMet,
    run: impl Fn(&[&TestCase]) -> Result<Vec<TestRun>, RunError> + Sync,
    learn: impl Fn(&[&TestCase], &[String]) + Sync,
    rounds: usize,
    mut publish: impl FnMut(usize, Vec<(usize, Option<Attempt>)>, Option<MetFault>) -> bool,
) -> (usize, Option<StopKind>) {
    let started = std::sync::atomic::AtomicUsize::new(0);
    let run = |unit: &[&TestCase]| {
        let outcome = run(unit);
        if !matches!(&outcome, Err(error) if !error.started) { started.fetch_add(1, Ordering::Relaxed); }
        outcome
    };
    let alone = |job: &Job| jobs <= 1 || job.iter().any(|case| exclusive.contains(&case.id));
    let made = AtomicBool::new(false);
    let room = |unit: &[&TestCase]| ready(need(unit)) == Ready::Yes;
    let mut offset = 0;
    for group in units.chunk_by(|a, b| alone(a) == alone(b)) {
        let width = if alone(&group[0]) { 1 } else { jobs.min(group.len()) };
        let queue = Mutex::new(group.iter().enumerate());
        let halted = AtomicBool::new(false);
        let stop = || halted.store(true, Ordering::Release);
        let allowed = |fits: bool| {
            let now = Instant::now();
            let Some(kind) = launch_stop(deadline, told(), now, fits) else { return true };
            met.record(kind, None);
            false
        };
        let gate = || !halted.load(Ordering::Acquire) && !shut() && allowed(true);
        let fits = |unit: &[&TestCase]| allowed(room(unit));
        let pick = || pick_unit(&queue, &made, &units[offset + group.len()..], gate, room, allowed, stop);
        let attempt = |unit: &[&TestCase]| -> Option<Result<Vec<TestRun>, RunError>> {
            let mut outcome = run(unit);
            for _ in 0..rounds {
                let Err(RunError { ending: Ending::Learned(programs), .. }) = &outcome else { break };
                learn(unit, programs);
                if !gate() {
                    stop();
                    return None;
                }
                if !fits(unit) { return None; }
                outcome = run(unit);
            }
            Some(outcome)
        };
        let complete = std::thread::scope(|scope| {
            let (send, receive) = mpsc::channel();
            for _ in 0..width {
                let (send, pick, attempt, gate, fits, stop) =
                    (send.clone(), &pick, &attempt, &gate, &fits, &stop);
                scope.spawn(move || while let Some((index, unit)) = pick() {
                    let submit = |batch, late| {
                        let (reply, answer) = mpsc::channel();
                        send.send((index, batch, late, reply)).is_ok() && answer.recv().unwrap_or(false)
                    };
                    let pending = run_unit(unit, gate, fits, stop, attempt, submit);
                    if !submit(pending, None) { return; }
                });
            }
            drop(send);
            let mut failed = false;
            for (index, batch, late, reply) in receive {
                let proceed = batch.is_empty() || publish(offset + index, batch, late);
                if !proceed {
                    stop();
                    failed = true;
                }
                let _ = reply.send(proceed);
            }
            !failed && !halted.load(Ordering::Acquire)
        });
        if !complete { break; }
        offset += group.len();
    }
    (started.load(Ordering::Relaxed), met.kind())
}

fn pick_unit<'a, 'c>(
    queue: &Mutex<impl Iterator<Item = (usize, &'a Job<'c>)>>,
    made: &AtomicBool,
    later: &[Job],
    gate: impl Fn() -> bool,
    room: impl Fn(&[&TestCase]) -> bool,
    allowed: impl Fn(bool) -> bool,
    stop: impl Fn(),
) -> Option<(usize, &'a Job<'c>)> {
    let Ok(mut next) = queue.lock() else { stop(); return None };
    let mut held = None;
    for (index, unit) in next.by_ref() {
        if !gate() { return None; }
        if room(unit) {
            if held.is_some() { allowed(false); }
            made.store(true, Ordering::Relaxed);
            return Some((index, unit));
        }
        if made.load(Ordering::Relaxed) || held.is_some() {
            allowed(false);
        } else {
            held = Some((index, unit));
        }
    }
    let first = held?;
    if later.iter().any(|unit| room(unit)) {
        allowed(false);
        return None;
    }
    made.store(true, Ordering::Relaxed);
    Some(first)
}
