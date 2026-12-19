use crate::diagnosis::diagnosis;
use crate::gone_files::gone_files;
use crate::listing_cause::listing_cause;
use crate::Refused;
use cjin_rows::Row;
use cjin_store::Store;

impl Refused {
    pub(crate) fn record_fatal(
        &mut self,
        source: String,
        error: String,
        current: &dyn Fn(&Row) -> String,
        db: &dyn Store,
    ) -> Result<(), String> {
        self.failed.push(source.clone());
        if let Some(message) = error.strip_prefix("4:") {
            self.faulted.push((source, message.to_owned()));
            return Ok(());
        }
        let message = error.strip_prefix("1:").unwrap_or(&error);
        self.messages.push(format!("{source}: {message}"));
        let lines = gone_files(current, db, &db.inventories_of(&source)?);
        self.fatal.get_or_insert_with(|| listing_cause(diagnosis(lines, error)));
        Ok(())
    }
}
