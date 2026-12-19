use crate::{answering::answering, failure_of::failure_of};
use cjin_rows::Row;
use cjin_store::Store;

pub fn kept_failure(
    db: &dyn Store,
    source: &str,
    current: &dyn Fn(&Row) -> String,
    tracked: &dyn Fn(&str) -> bool,
) -> Result<Option<String>, String> {
    Ok(answering(db, source, current, tracked, true)?.as_ref().and_then(failure_of).map(str::to_owned))
}
