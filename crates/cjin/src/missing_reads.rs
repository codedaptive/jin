use crate::store_call::StoreCall;
use cjin_rows::Row;
use cjin_store::BuildReads;
use std::collections::BTreeSet;
use store_memory::Memory;

pub(crate) struct MissingReads<'a> {
    reads: &'a (dyn BuildReads + Sync),
    call: &'a StoreCall,
    fresh: Memory,
}

impl<'a> MissingReads<'a> {
    pub(crate) fn new(reads: &'a (dyn BuildReads + Sync), call: &'a StoreCall) -> MissingReads<'a> {
        Self { reads, call, fresh: Memory::default() }
    }

    fn route<T>(&self, action: impl Fn(&dyn BuildReads) -> Result<T, String>) -> Result<T, String> {
        match self.call.or_missing(|| action(self.reads).map(Some))? {
            Some(value) => Ok(value),
            None => action(&self.fresh),
        }
    }
}

impl BuildReads for MissingReads<'_> {
    fn programs(&self, test: &str) -> Result<BTreeSet<String>, String> {
        self.route(|reads| reads.programs(test))
    }

    fn learn_program(&self, test: &str, program: &str) -> Result<(), String> {
        self.route(|reads| reads.learn_program(test, program))
    }

    fn build_reads(&self, unit: &str, artifact: &str) -> Result<Option<Vec<Row>>, String> {
        self.route(|reads| reads.build_reads(unit, artifact))
    }

    fn save_build_reads(&self, unit: &str, artifact: &str, rows: &[Row]) -> Result<(), String> {
        self.route(|reads| reads.save_build_reads(unit, artifact, rows))
    }
}

#[cfg(test)]
#[path = "missing_reads_tests.rs"]
mod tests;
