use super::Database;
use cjin_store::{SetAside, Store};

impl Store for Database {
    fn set_aside(&self) -> Option<SetAside> {
        self.5.clone()
    }
}
