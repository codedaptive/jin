use std::time::Duration;

pub trait Budget: Sync {
    fn fits(&self, need: Duration) -> bool;
    fn spend(&self);
}
