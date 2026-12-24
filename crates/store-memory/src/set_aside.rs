use super::Memory;
use cjin_store::{SetAside, Store};

impl Store for Memory {
    fn set_aside(&self) -> Option<SetAside> {
        self.4.clone()
    }
}
