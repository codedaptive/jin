use crate::WaitEnd;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

pub(crate) trait Waitable {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn look(&mut self);
    fn stop_tree(&mut self);
    fn term(&mut self) {}
    fn end_family(&mut self) {}
    fn term_left(&mut self) {}
    fn has_family(&self) -> bool { false }
    fn now(&self) -> Instant { Instant::now() }
    fn pause(&mut self, duration: Duration) { std::thread::sleep(duration); }
    fn second_stop(&self) -> bool { procio::kill_requested() }

    fn finish_stopped(&mut self, onset: Option<Instant>, cutoff: Option<Instant>, mut termed: bool) {
        if let Some(at) = onset {
            let grace = at + procio::STOP_GRACE;
            let end = cutoff.map_or(grace, |limit| limit.min(grace));
            while self.has_family() && self.now() < end && !self.second_stop() {
                if !termed {
                    self.term_left();
                    termed = true;
                }
                self.pause(Duration::from_millis(10).min(end.saturating_duration_since(self.now())));
            }
        }
        self.end_family();
    }
}

pub(crate) struct Watched<'a> {
    pub(crate) child: &'a mut Child,
    pub(crate) family: &'a mut crate::Family,
}

impl Waitable for Watched<'_> {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn look(&mut self) { self.family.look(self.child.id()); }
    fn stop_tree(&mut self) { self.family.stop(self.child); }
    fn term(&mut self) { crate::bounded::term_family(self.child, self.family); }

    #[cfg(unix)]
    fn term_left(&mut self) { self.family.term(self.child.id()); }

    fn has_family(&self) -> bool {
        cfg!(windows) || self.family.seen.iter().any(|(&pid, &start)| procio::process_start_at(pid) == Some(start))
    }

    fn end_family(&mut self) {
        self.family.end(self.child.id());
    }
}

pub(crate) fn wait_on<W: Waitable>(
    child: &mut W,
    (until, bound): (Option<Instant>, Option<Instant>),
    tie: fn(Instant, Instant) -> bool,
    owns_family: bool,
    signals: impl Fn() -> (bool, bool),
    stop_at: impl Fn() -> Option<Instant>,
    ended: impl FnOnce(bool),
) -> Result<WaitEnd, String> {
    let mut told = procio::ToldStop::default();
    let mut next_look = child.now();
    let own_limit = until.is_some_and(|end| bound.is_none_or(|b| end < b));
    let cutoff = until.into_iter().chain(bound).min();
    let passed = |now: Instant| cutoff.filter(|end| now >= *end);
    let stopped_first = |end: Instant| {
        stop_at().is_some_and(|at| tie(at, end) && bound.is_none_or(|b| procio::stop_before(at, b)))
    };
    let end_at = |end: Instant| {
        if stopped_first(end) { (Ok(WaitEnd::Stopped), true) } else { (Ok(WaitEnd::Deadline), false) }
    };
    let look = |child: &mut W, sent: bool| {
        look_once(child, own_limit, owns_family, |now| {
            let end = passed(now);
            (end.is_some(), end.map_or_else(|| sent || signals().0, stopped_first))
        }, |child| child.finish_stopped(stop_at(), cutoff, sent))
    };
    let (end, after_stop) = loop {
        let (requested, due) = signals();
        if let Some(seen) = look(child, told.sent()) {
            break seen;
        }
        if told.step(requested && passed(child.now()).is_none(), due, || child.term()) {
            let bound = passed(child.now());
            child.stop_tree();
            break bound.map_or((Ok(WaitEnd::Stopped), requested), end_at);
        }
        if let Some(end) = passed(child.now()) {
            if let Some(seen) = look(child, told.sent()) {
                break seen;
            }
            child.stop_tree();
            break end_at(end);
        }
        if child.now() >= next_look {
            child.look();
            next_look = child.now() + Duration::from_millis(250);
        }
        child.pause(Duration::from_millis(10));
    };
    ended(after_stop);
    end
}

fn look_once<W: Waitable>(
    child: &mut W, own_limit: bool, owns_family: bool,
    known: impl FnOnce(Instant) -> (bool, bool), stopped: impl FnOnce(&mut W),
) -> Option<(Result<WaitEnd, String>, bool)> {
    let seen = child.try_wait().transpose()?;
    let (past, stop_known) = known(child.now());
    match seen {
        Ok(_) if stop_known => {
            stopped(child);
            Some((Ok(WaitEnd::Stopped), true))
        }
        Ok(_) if past && own_limit => {
            child.end_family();
            Some((Ok(WaitEnd::Deadline), false))
        }
        Ok(status) => {
            if owns_family {
                child.end_family();
            }
            Some((Ok(WaitEnd::Exited(status)), false))
        }
        Err(error) => {
            child.stop_tree();
            match crate::failed_look::failed_look(
                (past && !stop_known).then_some(procio::StopCause::OverLimit), stop_known, error.to_string(), Instant::now(),
            ) {
                Ok(procio::StopCause::Told) => Some((Ok(WaitEnd::Stopped), true)),
                Ok(_) => Some((Ok(WaitEnd::Deadline), false)),
                Err(reason) => Some((Err(reason), false)),
            }
        }
    }
}

#[cfg(test)]
#[path = "wait_stoppable_tests.rs"]
mod tests;
