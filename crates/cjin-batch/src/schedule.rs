//! Workers own their traces. Only the calling thread publishes results, in plan order.
use cjin_cases::TestCase;
use cjin_runner::{RunError, TestRun};
use std::collections::BTreeMap;
use std::sync::{mpsc, Mutex};

type Attempt = Result<TestRun, RunError>;

/// Stop assigning work as soon as a worker sees an invalid plan. Drain all earlier
/// attempts before reporting the error. Later speculative results never reach the store.
pub(super) fn schedule(
    cases: &[(TestCase, Vec<String>)],
    jobs: usize,
    mut ready: impl FnMut() -> bool + Send,
    run: impl Fn(&TestCase) -> Attempt + Sync,
    mut publish: impl FnMut(usize, Attempt) -> bool,
) {
    if jobs <= 1 {
        for (index, (case, _)) in cases.iter().enumerate() {
            if !ready() || !publish(index, run(case)) {
                break;
            }
        }
        return;
    }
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
                    return;
                }
                next += 1;
            }
        }
    });
}
