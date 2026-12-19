use crate::gone_files::gone_files;
use crate::Refused;
use cjin_rows::Row;
use cjin_store::Store;

pub(crate) fn refuse_failed(refused: &mut Refused, current: &dyn Fn(&Row) -> String, db: &dyn Store, source: &str, message: String, fatal: bool) -> Result<(), String> {
    refused.failed.push(source.to_string());
    refused.messages.push(format!("{source}: {}", message.trim_start_matches("3:")));
    let cause = gone_files(current, db, &db.inventories_of(source)?, message);
    refused.fatal.get_or_insert_with(|| if fatal { listing_cause(cause) } else { build_stop(cause) });
    Ok(())
}

fn build_stop(cause: String) -> String {
    if cause.starts_with("1:") { cause } else { format!("1:{}", cause.trim_start_matches("3:")) }
}

fn listing_cause(cause: String) -> String {
    if cause.starts_with("1:") {
        return cause;
    }
    let text = cause.trim_start_matches("3:");
    if cjin_report::ToolFault::from_text(text).is_some() {
        format!("4:{text}")
    } else {
        cjin_report::ToolFault::internal().error(text)
    }
}
