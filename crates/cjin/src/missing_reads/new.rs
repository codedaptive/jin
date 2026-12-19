use super::MissingReads;
use crate::store_call::StoreCall;
use cjin_store::BuildReads;
use store_memory::Memory;

impl<'a> MissingReads<'a> {
    pub(crate) fn new(reads: &'a (dyn BuildReads + Sync), call: &'a StoreCall) -> MissingReads<'a> {
        Self { reads, call, fresh: Memory::default() }
    }
}
