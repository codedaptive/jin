use crate::{Newest, Registrations};
use cjin_rows::Row;
use std::collections::HashMap;

pub trait RegistrationIndex {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String>;
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        Ok(self.registrations_of(tests)?.latest_key)
    }
    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String>;
}
