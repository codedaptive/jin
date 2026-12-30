#[cfg(test)]
#[path = "schedule_tests.rs"]
mod tests;

use crate::{run_unit::run_unit, stop_met::StopMet};
use cjin_cases::TestCase;
use cjin_runner::{first_no, Ending, GateNo, MetFault, Permit, RunError, StopKind, TestRun};
use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Mutex, PoisonError};
use std::time::Instant;

type Attempt = Result<TestRun, RunError>;
type Outcome = Result<Vec<TestRun>, RunError>;
type Job<'a> = Vec<&'a TestCase>;

#[allow(clippy::too_many_arguments)]
pub(super) fn schedule(
    failed_root: impl Fn(&[&TestCase]) -> bool + Sync,
    units: &[Job],
    jobs: usize,
    exclusive: &BTreeSet<String>,
    permit: &dyn Permit,
    deadline: Option<Instant>,
    told: impl Fn() -> Option<Instant> + Sync,
    met: &StopMet,
    run: impl Fn(&[&TestCase]) -> Outcome + Sync,
    learn: impl Fn(&[&TestCase], &[String]) + Sync,
    rounds: usize,
    mut publish: impl FnMut(usize, Vec<(usize, Option<Attempt>)>, Option<MetFault>) -> bool,
) -> Option<StopKind> {
    let alone = |job: &Job| jobs <= 1 || job.iter().any(|case| exclusive.contains(&case.id));
    let resolved = Mutex::new(vec![false; units.len()]);
    let resolve = |at: usize| resolved.lock().unwrap_or_else(PoisonError::into_inner)[at] = true;
    let head_fits = |unit: &[&TestCase]| {
        if permit.first_granted().is_some() { return false; }
        let resolved = resolved.lock().unwrap_or_else(PoisonError::into_inner);
        let mut waiting = units.iter().zip(resolved.iter()).filter(|&(job, &done)| !done && !failed_root(job));
        let Some((head, _)) = waiting.next() else { return false };
        if !unit.first().is_some_and(|case| head.contains(case)) || waiting.any(|(later, _)| permit.fits(later)) {
            return false;
        }
        permit.head(head);
        permit.fits(unit)
    };
    let defers = |unit: &[&TestCase]| permit.first_granted().is_none() && !permit.fits(unit);
    let groups = |last: bool| units.chunk_by(|a, b| alone(a) == alone(b))
        .scan(0, move |end, group| { *end += group.len(); Some((last, *end - group.len(), group)) });
    for (last, base, group) in groups(false).chain(groups(true)) {
        if last && resolved.lock().unwrap_or_else(PoisonError::into_inner)[base..base + group.len()].iter().all(|&done| done) { continue; }
        let width = if last || alone(&group[0]) { 1 } else { jobs.min(group.len()) };
        let queue = Mutex::new(group.iter().enumerate());
        let halted = AtomicBool::new(false);
        let stop = || {
            permit.halt();
            halted.store(true, Ordering::Release);
        };
        let refusal = || {
            let told = told();
            first_no(permit.shut_at(), deadline, told, Instant::now())
        };
        let allowed = || {
            match refusal() {
                Some(GateNo::End(kind)) => {
                    met.record(kind, None);
                    stop();
                }
                Some(GateNo::Store) => halted.store(true, Ordering::Release),
                None => return true,
            }
            false
        };
        let launching = || !halted.load(Ordering::Acquire) && allowed();
        let gate = || launching() && permit.checks_passed();
        let fits = |unit: &[&TestCase]| {
            if failed_root(unit) { return false; }
            let fit = refusal().is_none() && (permit.fits(unit) || head_fits(unit));
            match refusal() {
                Some(GateNo::End(kind)) => met.record(kind, None),
                Some(GateNo::Store) => {}
                None if fit => return true,
                None => met.record(StopKind::PassedOver, None),
            }
            false
        };
        let pick = || {
            let Ok(mut next) = queue.lock() else { stop(); return None };
            for job in next.by_ref() {
                let at = base + job.0;
                if last && resolved.lock().unwrap_or_else(PoisonError::into_inner)[at] { continue; }
                if (last || !failed_root(job.1)) && gate() {
                    if last || !defers(job.1) { return Some(job); }
                    continue;
                }
                if halted.load(Ordering::Acquire) { break; }
                resolve(at);
            }
            None
        };
        let granted = |unit: &[&TestCase]| {
            if !gate() { return None; }
            Some(run(unit)).filter(|outcome| !matches!(outcome, Err(RunError { ending: Ending::NotStarted { .. }, .. })))
        };
        let attempt = |unit: &[&TestCase]| -> Option<Outcome> {
            let mut outcome = granted(unit)?;
            for _ in 0..rounds {
                let Err(RunError { ending: Ending::Learned(programs), .. }) = &outcome else { break };
                learn(unit, programs);
                if !gate() || !fits(unit) { return None; }
                outcome = granted(unit)?;
            }
            Some(outcome)
        };
        let complete = std::thread::scope(|scope| {
            let (send, receive) = mpsc::channel();
            for _ in 0..width {
                let (send, pick, attempt, launching, fits, stop, resolve) =
                    (send.clone(), &pick, &attempt, &launching, &fits, &stop, &resolve);
                scope.spawn(move || while let Some((index, unit)) = pick() {
                    let submit = |batch, late| {
                        let (reply, answer) = mpsc::channel();
                        send.send((index, batch, late, reply)).is_ok() && answer.recv().unwrap_or(false)
                    };
                    let pending = run_unit(unit, launching, fits, stop, attempt, submit);
                    resolve(base + index);
                    if !submit(pending, None) { return; }
                });
            }
            drop(send);
            let mut failed = false;
            for (index, batch, late, reply) in receive {
                let proceed = batch.is_empty() || publish(base + index, batch, late);
                failed |= !proceed;
                if permit.shut_at().is_some() {
                    allowed();
                } else if !proceed {
                    stop();
                }
                let _ = reply.send(proceed);
            }
            !failed && !halted.load(Ordering::Acquire)
        });
        if !complete { break; }
    }
    met.kind()
}
