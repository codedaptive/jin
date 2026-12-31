mod build_reads;
mod new;

use crate::store_call::StoreCall;
use cjin_store::BuildReads;
use std::collections::BTreeSet;
use std::sync::Mutex;
use store_memory::Memory;

pub(crate) struct MissingReads<'a> {
    reads: &'a (dyn BuildReads + Sync),
    call: &'a StoreCall,
    mode: ccsrv_db::OpenMode,
    fresh: Memory,
    written: Mutex<BTreeSet<String>>,
}
