use super::UnusableStore;
use cjin_rows::Row;
use cjin_store::{RegistrationIndex, Registrations, Unusable};

impl RegistrationIndex for UnusableStore {
    fn registrations_of(&self, _: &[String]) -> Result<Registrations, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }

    fn rows_of(&self, _: &str, _: &str) -> Result<Vec<Row>, String> {
        Err(Unusable::new(self.0.clone()).to_string())
    }
}
