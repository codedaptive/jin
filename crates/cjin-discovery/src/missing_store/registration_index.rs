use super::MissingStore;
use cjin_rows::Row;
use cjin_store::{RegistrationIndex, Registrations};
use std::collections::HashMap;

impl RegistrationIndex for MissingStore<'_> {
    fn registrations_of(&self, tests: &[String]) -> Result<Registrations, String> {
        Ok(self.read(|s| s.registrations_of(tests)))
    }

    fn rows_of(&self, test: &str, key: &str) -> Result<Vec<Row>, String> {
        Ok(self.read(|s| s.rows_of(test, key)))
    }

    fn file_times_of(&self, files: &[(String, String)]) -> Result<HashMap<(String, String), i64>, String> {
        Ok(self.read(|s| s.file_times_of(files)))
    }
}
