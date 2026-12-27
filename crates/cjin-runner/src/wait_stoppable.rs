use crate::WaitEnd;
use std::process::{Child, ExitStatus};
use std::time::{Duration, Instant};

pub(crate) trait Waitable {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>>;
    fn look(&mut self);
    fn stop_tree(&mut self);
    fn term(&mut self) {}
    fn end_family(&mut self) {}
}

pub(crate) struct Watched<'a> {
    pub(crate) child: &'a mut Child,
    pub(crate) family: &'a mut crate::Family,
}

impl Waitable for Watched<'_> {
    fn try_wait(&mut self) -> std::io::Result<Option<ExitStatus>> {
        self.child.try_wait()
    }

    fn look(&mut self) {
        self.family.look(self.child.id());
    }

    fn stop_tree(&mut self) {
        self.family.stop(self.child);
    }

    fn term(&mut self) {
        crate::bounded::term_family(self.child, self.family);
    }

    fn end_family(&mut self) {
        self.family.end(self.child.id());
    }
}

pub(crate) fn wait_on(
    child: &mut impl Waitable,
    until: Option<Instant>,
    bound: Option<Instant>,
    tie: fn(Instant, Instant) -> bool,
    signals: impl Fn() -> (bool, bool),
    stop_at: impl Fn() -> Option<Instant>,
    ended: impl FnOnce(bool),
) -> Result<WaitEnd, String> {
    let mut told = procio::ToldStop::default();
    let mut next_look = Instant::now();
    let own_limit = until.is_some_and(|end| bound.is_none_or(|b| end < b));
    let passed = || until.filter(|end| Instant::now() >= *end);
    let stopped_first = |end: Instant| {
        stop_at().is_some_and(|at| tie(at, end) && bound.is_none_or(|b| procio::stop_before(at, b)))
    };
    let end_at = |end: Instant| {
        if stopped_first(end) { (Ok(WaitEnd::Stopped), true) } else { (Ok(WaitEnd::Deadline), false) }
    };
    let (end, after_stop) = loop {
        let (requested, due) = signals();
        if let Some(seen) = look_once(child, own_limit, || {
            let end = passed();
            (end.is_some(), end.map_or_else(|| told.sent() || signals().0, stopped_first))
        }) {
            break seen;
        }
        if told.step(requested, due, || child.term()) {
            let bound = passed();
            child.stop_tree();
            break bound.map_or((Ok(WaitEnd::Stopped), requested), end_at);
        }
        if let Some(end) = passed() {
            if let Some(seen) = look_once(child, own_limit, || (true, stopped_first(end))) {
                break seen;
            }
            child.stop_tree();
            break end_at(end);
        }
        if Instant::now() >= next_look {
            child.look();
            next_look = Instant::now() + Duration::from_millis(250);
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    ended(after_stop);
    end
}

fn look_once(
    child: &mut impl Waitable, own_limit: bool, known: impl FnOnce() -> (bool, bool),
) -> Option<(Result<WaitEnd, String>, bool)> {
    let seen = child.try_wait().transpose()?;
    let (past, stop_known) = known();
    match seen {
        Ok(_) if stop_known => {
            child.end_family();
            Some((Ok(WaitEnd::Stopped), true))
        }
        Ok(_) if past && own_limit => {
            child.end_family();
            Some((Ok(WaitEnd::Deadline), false))
        }
        Ok(status) => Some((Ok(WaitEnd::Exited(status)), false)),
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
