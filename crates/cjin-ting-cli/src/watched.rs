use std::process::Child;

pub(crate) struct Watched {
    pub(crate) children: Vec<Child>,
    pub(crate) ended_on_stop: usize,
}

impl Watched {
    pub(crate) fn stop_all(&mut self) -> usize {
        let mut ended = 0;
        for mut child in self.children.drain(..) {
            if matches!(child.try_wait(), Ok(None)) {
                ended += 1;
            }
            cjin_runner::stop_tree(&mut child);
        }
        ended
    }
}
