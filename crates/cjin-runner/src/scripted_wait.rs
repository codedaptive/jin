use std::collections::VecDeque;
use std::io;
use std::process::ExitStatus;
use std::time::Instant;

#[derive(Default)]
pub struct ScriptedWait {
    pub answers: VecDeque<io::Result<Option<ExitStatus>>>,
    pub stops: usize,
    pub looks: usize,
    pub terms: usize,
    pub ends: usize,
    pub stop_at: Option<Instant>,
    pub bound: Option<Instant>,
    pub tie: Option<fn(Instant, Instant) -> bool>,
}

impl crate::wait_stoppable::Waitable for ScriptedWait {
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        self.answers.pop_front().unwrap_or_else(|| Err(io::Error::other("the script has no more answers")))
    }

    fn look(&mut self) {
        self.looks += 1;
    }

    fn stop_tree(&mut self) {
        self.stops += 1;
    }

    fn end_family(&mut self) {
        self.ends += 1;
    }

    fn term(&mut self) {
        self.terms += 1;
    }
}
