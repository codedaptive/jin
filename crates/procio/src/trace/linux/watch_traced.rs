use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::failed_wait::failed_wait;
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

pub(crate) fn watch_traced(
    spec: &RunSpec,
    tracer: &mut Tracer,
    start: Instant,
) -> (Outcome, Option<Duration>, Option<Instant>) {
    let program = spec.cmd.program.to_string_lossy();
    let mut tick = Tick::new(spec.hang_window);
    let mut next_tick = Duration::ZERO;
    let (stopped, seen) = loop {
        if tracer.root_end.is_some() {
            break (None, Some(Instant::now()));
        }
        let step = tracer.step(WNOHANG);
        if tracer.root_end.is_some() {
            break (None, Some(Instant::now()));
        }
        if step == Step::NoTracees {
            break (None, None);
        }
        if start.elapsed() >= next_tick {
            let read_from = start.elapsed();
            let rows = read_process_table();
            let (cause, elapsed) = tick.sample(spec, &program, tracer.root as u32, rows, read_from, start);
            if cause.is_some() {
                break (cause, None);
            }
            next_tick = elapsed + spec.tick;
        }
        if step == Step::Idle {
            thread::sleep(IDLE);
        }
    };
    let met = Instant::now();
    let requested = crate::stop_requested();
    let own = matches!(tracer.root_end, Some(WaitEvent::Exited { .. }) | Some(WaitEvent::Killed { .. }));
    if !tracer.tracees.is_empty() {
        stop_traced(tracer, spec.kill_grace, || {
            tick.alive(spec, &program, start.elapsed(), |tick| output_len(spec, &mut tick.lens))
        });
    }
    let cpu = tick.finish(spec);
    let outcome = match tracer.root_end {
        Some(WaitEvent::Exited { code }) => exit_outcome(Some(code), None, stopped, requested, met),
        Some(WaitEvent::Killed { signal }) => exit_outcome(None, Some(signal), stopped, requested, met),
        _ => failed_wait(stopped, requested, format!("could not wait for {program}"), met),
    };
    if crate::ended_by_jin::ended_by_jin(stopped.is_some(), own, requested) {
        crate::note_run_end();
    }
    (outcome, cpu, seen)
}
