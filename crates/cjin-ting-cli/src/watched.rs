pub(crate) struct Watched {
    pub(crate) handles: Vec<std::thread::JoinHandle<bool>>,
    pub(crate) ended_on_stop: usize,
}
