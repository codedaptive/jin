pub(crate) trait Reap {
    fn kill(&mut self);
    fn wait(&mut self);
}
