use super::MissingReads;
use crate::store_call::StoreCall;
use ccsrv_db::OpenMode;
use cjin_store::BuildReads;
use store_memory::Memory;

impl<'a> MissingReads<'a> {
    pub(crate) fn new(reads: &'a (dyn BuildReads + Sync), call: &'a StoreCall, mode: OpenMode) -> MissingReads<'a> {
        Self { reads, call, mode, fresh: Memory::default(), written: Default::default() }
    }
}
