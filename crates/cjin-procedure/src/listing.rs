use cjin_repo::FileStates;
use cjin_store::Store;

pub fn remember_listing(_store: &(dyn Store + Sync), _states: &FileStates, _source: &str, _why: Option<&str>) -> Result<(), String> {
    Ok(())
}
