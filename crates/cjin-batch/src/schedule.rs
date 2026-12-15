//! Workers own their traces. Only the calling thread publishes results, in plan order.
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{mpsc, Mutex};

type Attempt = Result<TestRun, RunError>;

/// Drain the pool before a nested build. Check the remaining wall time after the
/// drain, so waiting for earlier tests cannot consume a new test's deadline.
pub(super) fn schedule(
    cases: &[(TestCase, Vec<String>)],
    jobs: usize,
    exclusive: &BTreeSet<String>,
    mut ready: impl FnMut() -> bool + Send,
    run: impl Fn(&TestCase) -> Attempt + Sync,
    mut publish: impl FnMut(usize, Attempt) -> bool,
) {
    let alone = |case: &TestCase| jobs <= 1 || exclusive.contains(&case.id);
    let mut offset = 0;
    for group in cases.chunk_by(|a, b| alone(&a.0) == alone(&b.0)) {
        if alone(&group[0].0) {
            for (case, _) in group {
                if !ready() || !publish(offset, run(case)) {
                    return;
                }
                offset += 1;
            }
        } else {
            if !parallel(group, jobs, &mut ready, &run, |i, result| publish(offset + i, result)) {
                return;
            }
            offset += group.len();
        }
    }
}

/// Stop assigning work on an invalid plan. Only a fully published group permits the next one.
fn parallel(
    cases: &[(TestCase, Vec<String>)],
    jobs: usize,
    ready: impl FnMut() -> bool + Send,
    run: impl Fn(&TestCase) -> Attempt + Sync,
    mut publish: impl FnMut(usize, Attempt) -> bool,
) -> bool {
    struct Queue<F> {
        next: usize,
        ready: F,
        stopped: bool,
    }
    let queue = Mutex::new(Queue { next: 0, ready, stopped: false });
    std::thread::scope(|scope| {
        let (send, receive) = mpsc::channel();
        for _ in 0..jobs.min(cases.len()) {
            let (send, queue, run) = (send.clone(), &queue, &run);
            scope.spawn(move || loop {
                let index = {
                    let mut state = queue.lock().unwrap();
                    if state.stopped || state.next == cases.len() || !(state.ready)() {
                        state.stopped = true;
                        return;
                    }
                    state.next += 1;
                    state.next - 1
                };
                let result = run(&cases[index].0);
                if matches!(result, Err(RunError::Fatal(_) | RunError::Pending { tree_changed: true, .. })) {
                    queue.lock().unwrap().stopped = true;
                }
                if send.send((index, result)).is_err() {
                    return;
                }
            });
        }
        drop(send);
        let mut done = BTreeMap::new();
        let mut next = 0;
        for (index, result) in receive {
            done.insert(index, result);
            while let Some(attempt) = done.remove(&next) {
                if !publish(next, attempt) {
                    queue.lock().unwrap().stopped = true;
                    return false;
                }
                next += 1;
            }
        }
        next == cases.len()
    })
}
