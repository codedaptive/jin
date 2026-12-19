use std::process::Child;

pub(crate) struct Watched {
    pub(crate) children: Vec<Child>,
    pub(crate) ended_on_stop: usize,
}
