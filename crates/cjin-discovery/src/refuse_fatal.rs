use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, gone_files::gone_files, listing_text, Refused};
use cjin_cases::ToolFault;
use cjin_rows::Row;
use cjin_store::Store;

impl Refused {
    pub(crate) fn refuse_fatal(
        &mut self, held: &mut Vec<(String, String, String)>, source: String, error: String,
        db: &dyn Store, current: &dyn Fn(&Row) -> String,
    ) -> Result<(), String> {
        if error.starts_with("4:") && (cjin_runner::stop_requested() || timed_out_at_bound(&error)) {
            return Err(bounded_listing(&error));
        }
        self.failed.push(source.clone());
        let shown = bounded_listing(&error);
        if let Some(message) = shown.strip_prefix("4:").filter(|message| ToolFault::from_text(message).is_some()) {
            self.faulted.push((source, message.to_owned()));
            return Ok(());
        }
        let message = format!("{source}: {}", listing_text(&shown));
        let whole = format!("{source}: {}", listing_text(&error));
        let cause = match error.strip_prefix("1:") {
            Some(build) => bounded_listing(&match diagnosis(gone_files(current, db, &db.inventories_of(&source)?), build.to_owned()) {
                cause if cause.starts_with("1:") => cause,
                cause => format!("1:{cause}"),
            }),
            None => shown,
        };
        self.keep_fatal(held, source, message, whole, cause);
        Ok(())
    }
}

fn timed_out_at_bound(error: &str) -> bool {
    crate::past_bound() && (cjin_runner::at_bound(error)
        || ToolFault::from_text(error).is_some_and(|fault| fault.reason == "listing-timeout"))
}
