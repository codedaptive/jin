use crate::held::Held;

pub(crate) struct Watched {
    pub(crate) children: Vec<Held>,
    pub(crate) ended_on_stop: usize,
}
