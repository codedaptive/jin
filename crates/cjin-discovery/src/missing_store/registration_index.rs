use super::MissingStore;
use cjin_rows::Row;
use cjin_store::{Newest, RegistrationIndex, Registrations};
use std::collections::HashMap;

impl RegistrationIndex for MissingStore<'_> {
    fn latest_keys(&self, tests: &[String]) -> Result<HashMap<String, Newest>, String> {
        Ok(self.read(|s| s.latest_keys(tests)))
    }

    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        Ok(self.read(|s| s.registrations_of(tests)))
    }

    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        Ok(self.read(|s| s.rows_of(test, key)))
    }
}
