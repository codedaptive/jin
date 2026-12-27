use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, gone_files::gone_files, listing_text, Refused};
use cjin_cases::ToolFault;
use cjin_rows::Row;
use cjin_store::Store;

impl Refused {
    pub(crate) fn refuse_fatal(
        &mut self, source: String, error: String, db: &dyn Store, current: &dyn Fn(&Row) -> String,
    ) -> Result<(), String> {
        self.failed.push(source.clone());
        let shown = bounded_listing(&error);
        if let Some(message) = shown.strip_prefix("4:").filter(|message| ToolFault::from_text(message).is_some()) {
            self.faulted.push((source, message.to_owned()));
            return Ok(());
        }
        let message = format!("{source}: {}", listing_text(&shown));
        let whole = format!("{source}: {}", listing_text(error.strip_prefix("1:").unwrap_or(&error)));
        let cause = match error.strip_prefix("1:") {
            Some(build) => {
                let mut known = db.inventories_of(&source)?;
                if let Some((runner, root)) = source.split_once(':') {
                    known.extend(crate::enclosing_inventories::enclosing_inventories(db, runner, root)?);
                }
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
