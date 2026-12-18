use crate::gone_files::gone_files;
use crate::Refused;
use cjin_rows::Row;
use cjin_store::Store;

pub(crate) fn refuse_failed(refused: &mut Refused, current: &dyn Fn(&Row) -> String, db: &dyn Store, source: &str, message: String) -> Result<(), String> {
    refused.failed.push(source.to_string());
    refused.messages.push(format!("{source}: {}", message.trim_start_matches("3:")));
    let cause = gone_files(current, db, &db.inventories_of(source)?, message);
    refused.fatal.get_or_insert(cause);
    Ok(())
}
