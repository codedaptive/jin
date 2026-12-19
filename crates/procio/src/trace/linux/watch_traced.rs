use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::outcome::Outcome;
use crate::output_len::output_len;
use crate::read_process_table::read_process_table;
use crate::run_spec::RunSpec;
use crate::tick::Tick;
use crate::trace::linux::step::Step;
use crate::trace::linux::stop_traced::stop_traced;
use crate::trace::linux::sys::WNOHANG;
use crate::trace::linux::tracer::Tracer;
use crate::trace::linux::wait_event::WaitEvent;

pub(crate) const IDLE: Duration = Duration::from_millis(1);

pub(crate) fn watch_traced(spec: &RunSpec, tracer: &mut Tracer, start: Instant, leftovers: &mut Vec<u32>) -> (Outcome, Option<Duration>) {
    let program = spec.cmd.program.to_string_lossy();
    let mut tick = Tick::new(spec.hang_window);
    let mut next_tick = Duration::ZERO;
    let stopped = loop {
        if tracer.root_end.is_some() {
            break None;
        }
        let step = tracer.step(WNOHANG);
        if step == Step::NoTracees {
            break None;
        }
        if start.elapsed() >= next_tick {
            let read_from = start.elapsed();
            let rows = read_process_table();
            let (cause, elapsed) = tick.sample(spec, &program, tracer.root as u32, rows, read_from, start);
            if cause.is_some() {
                break cause;
            }
            next_tick = elapsed + spec.tick;
        }
        if step == Step::Idle {
            thread::sleep(IDLE);
        }
    };
    let ended_after_stop = crate::stop_requested();
    if tracer.root_end.is_some() && !tracer.tracees.is_empty() {
        if let Some(rows) = read_process_table() {
            leftovers.extend(rows.iter().filter(|r| !r.zombie && tracer.tracees.contains_key(&(r.pid as i32))).map(|r| r.pid));
        }
    }
    if !tracer.tracees.is_empty() {
        let grace = if tick.told.sent() { Duration::ZERO } else { spec.kill_grace };
        stop_traced(tracer, grace, || {
            tick.alive(spec, &program, start.elapsed(), |tick| output_len(spec, &mut tick.lens))
        });
    }
    let stopped = stopped.or(tick.told.sent().then_some(crate::stop_cause::StopCause::Told));
    let cpu = tick.finish(spec);
    let outcome = match tracer.root_end {
        Some(WaitEvent::Exited { code }) => exit_outcome(Some(code), None, stopped),
        Some(WaitEvent::Killed { signal }) => exit_outcome(None, Some(signal), stopped),
        _ => Outcome::CouldNotStart { reason: format!("could not wait for {program}") },
    };
    if ended_after_stop {
        crate::note_run_end();
    }
    (outcome, cpu)
}
