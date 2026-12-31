use crate::RunError;
use cjin_cases::TestCase;
use std::collections::BTreeMap;

pub trait Permit: Send + Sync {
    fn open(&self, durations: &BTreeMap<String, i64>, file_durations: &BTreeMap<String, i64>, files: &BTreeMap<String, String>);
    fn head(&self, cases: &[&TestCase]);
    fn checks_passed(&self) -> bool;
    fn fits(&self, cases: &[&TestCase]) -> bool;
    fn start(&self, cases: &[&TestCase]) -> Result<(), RunError>;
    fn first_granted(&self) -> Option<std::time::Instant>;
    fn started(&self);
    fn count(&self) -> usize;
    fn halt(&self);
    fn shut(&self, at: std::time::Instant);
    fn shut_at(&self) -> Option<std::time::Instant>;
}
