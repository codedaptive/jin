use crate::{Fed, Pipes};
use std::io::Result;
use std::thread::JoinHandle;
use std::time::Instant;

pub fn drain_fed(
    pipes: Pipes,
    writer: Option<JoinHandle<Result<()>>>,
    exited_ok: bool,
) -> Fed {
    let now = Instant::now();
    let end = crate::git_until::git_until(now, procio::PIPE_GRACE, crate::deadline()).0;
    drain_fed_with(pipes, writer, exited_ok, |done| {
        procio::drain_pipes(done, end.saturating_duration_since(Instant::now()));
    })
}

fn drain_fed_with(
    pipes: Pipes,
    mut writer: Option<JoinHandle<Result<()>>>,
    exited_ok: bool,
    wait: impl FnOnce(&mut dyn FnMut() -> bool),
) -> Fed {
    let drained = pipes.drain_waiting(|readers_done| {
        let mut done = || readers_done() && writer.as_ref().is_none_or(JoinHandle::is_finished);
        wait(&mut done);
    });
    let all_read = match writer.take() {
        None => true,
        Some(writer) if writer.is_finished() => {
            writer.join().is_ok_and(|result| result.is_ok()) || !exited_ok
        }
        Some(_) => false,
    };
    Fed { drained, all_read }
}

#[cfg(test)]
#[path = "drain_fed_tests.rs"]
mod tests;
