use super::held_tests::held_tests;
use super::init_listed::Unplaced;
use super::init_readers::init_readers;
use crate::context::Context;
use crate::store_call::StoreCall;
use crate::with_store::with_store;
use ccsrv_db::OpenMode;
use cjin_runner::RunFault;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn init_unreadable(
    open: &dyn Fn() -> Result<Context, RunFault>,
    files: &BTreeSet<String>,
    held: &BTreeMap<String, BTreeSet<String>>,
    unplaced: &Unplaced,
) -> Result<BTreeMap<String, BTreeSet<String>>, RunFault> {
    if files.is_empty() {
        return Ok(BTreeMap::new());
    }
    let ctx = open()?;
    let readers = with_store(&ctx, OpenMode::ReadOnly, &StoreCall::new(), &mut |db, _| init_readers(db, files).map_err(RunFault::from))?;
    Ok(files.iter().map(|file| {
        let readers = readers.get(file).into_iter().flatten().cloned();
        (file.clone(), super::dependent_tests::dependent_tests(readers, held_tests(file, held, unplaced)))
    }).collect())
}
