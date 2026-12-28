use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, gone_files::gone_files, listing_text, Refused};
use cjin_cases::ToolFault;
use cjin_rows::Row;
use cjin_store::Inventories;
use crate::MissingStore;

impl Refused {
    pub(crate) fn refuse_fatal(
        &mut self, runner: &str, root: &str, error: String, db: &MissingStore, current: &dyn Fn(&Row) -> String,
    ) -> Result<(), String> {
        let source = format!("{runner}:{root}");
        self.failed.push(source.clone());
        let shown = bounded_listing(&error);
        if let Some(fault) = ToolFault::from_text(&shown) {
            if fault.reason == cjin_cases::NO_TEMP_FOLDER && !shown.starts_with("1:") {
                self.temp_met.get_or_insert_with(std::time::Instant::now);
            }
            if let Some(message) = shown.strip_prefix("4:") {
                self.faulted.push((source, message.to_owned()));
                return Ok(());
            }
        }
        let message = format!("{source}: {}", listing_text(&shown));
        let whole = format!("{source}: {}", listing_text(error.strip_prefix("1:").unwrap_or(&error)));
        let cause = match error.strip_prefix("1:") {
            Some(build) => {
                let known = db.inventories_of(&source)?;
                bounded_listing(&match diagnosis(gone_files(current, db, &known), build.to_owned()) {
                    cause if cause.starts_with("1:") => cause,
                    cause => format!("1:{cause}"),
                })
            }
            None => shown,
        };
        self.keep_fatal(source, message, whole, cause);
        Ok(())
    }
}
