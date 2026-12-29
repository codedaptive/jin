use std::thread;
use std::time::{Duration, Instant};

use crate::exit_outcome::exit_outcome;
use crate::failed_wait::failed_wait;
use crate::first_reached::first_reached;
use crate::watched::Watched;
use crate::output_len::output_len;
use crate::read_process_table::read_process_table;
use crate::run_spec::RunSpec;
use crate::stop_cause::StopCause;
use crate::grace_end::grace_end;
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
) -> Watched {
    let limit_at = spec.limit.map(|limit| start + limit);
    let program = spec.cmd.program.to_string_lossy();
    let mut tick = Tick::new(spec.hang_window);
    let (cause, kill_due) = monitor(spec, tracer, start, &program, &mut tick);
    let met = Instant::now();
    let stop_at = crate::stop_requested_at();
    let requested = stop_at.is_some_and(|at| at <= met);
    let (limit, stop_won) = first_reached(limit_at, None, stop_at, met);
    let first = limit == Some(StopCause::OverLimit);
    let stopped = cause.or(limit).or(stop_won.then_some(StopCause::Told));
    let seen = tracer.root_end.is_some().then_some(met);
    let early = !tracer.tracees.is_empty() && {
        let grace = grace_end(cause, stop_at, limit_at, met, kill_due || crate::kill_requested());
        stop_traced(tracer, grace, || {
            tick.alive(spec, &program, start.elapsed(), |tick| output_len(spec, &mut tick.lens))
        })
    };
    let cpu = tick.finish(spec);
    let exited = early && stopped == Some(StopCause::Told);
    let seen = seen.or_else(|| exited.then(Instant::now));
    let outcome = match tracer.root_end {
        Some(WaitEvent::Exited { code }) => exit_outcome(Some(code), None, stopped, requested, met),
        Some(WaitEvent::Killed { signal }) => exit_outcome(None, Some(signal), stopped, requested, met),
        _ => failed_wait(stopped, requested, format!("could not wait for {program}"), met),
    };
    let ended = crate::ended_by_jin::ended_by_jin(requested, first);
    if ended {
        crate::note_run_end();
    }
    Watched { outcome, cpu, seen, ended_by_jin: ended }
}

fn monitor(
    spec: &RunSpec,
    tracer: &mut Tracer,
    start: Instant,
    program: &str,
    tick: &mut Tick,
) -> (Option<StopCause>, bool) {
    let limit_at = spec.limit.map(|limit| start + limit);
    let mut next_tick = Duration::ZERO;
    while tracer.root_end.is_none() {
        let step = tracer.step(WNOHANG);
        if tracer.root_end.is_some() || step == Step::NoTracees {
            break;
        }
        let urgent = crate::stop_requested() || limit_at.is_some_and(|at| Instant::now() >= at);
        if urgent || start.elapsed() >= next_tick {
            let read_from = start.elapsed();
            let rows = read_process_table();
            let (cause, kill_due, elapsed) = tick.sample(spec, program, tracer.root as u32, rows, read_from, start);
            if cause.is_some() {
                return (cause, kill_due);
            }
            next_tick = elapsed + spec.tick;
        }
        if step == Step::Idle {
            thread::sleep(IDLE);
        }
    }
    (None, false)
}
