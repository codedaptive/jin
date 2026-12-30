use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, listing_text, stranded_lines, MissingStore, Refused};
use cjin_cases::{RunnerConfig, ToolFault};
use cjin_rows::Row;
use std::time::Instant;

impl Refused {
    pub(crate) fn refuse_fatal(
        &mut self, runner: &RunnerConfig, configured: &RunnerConfig, root: &str, error: String,
        met: Option<Instant>, db: &MissingStore, current: &dyn Fn(&Row) -> String,
    ) -> Result<(), String> {
        let source = cjin_cases::source_key(&runner.name, root);
        self.failed.push(source.clone());
        let shown = bounded_listing(&error);
        if let Some(fault) = ToolFault::from_text(&shown) {
            if fault.reason == cjin_cases::NO_TEMP_FOLDER && !shown.starts_with("1:") {
                self.temp_met.get_or_insert_with(|| met.unwrap_or_else(Instant::now));
            }
            if let Some(message) = shown.strip_prefix("4:") {
                self.faulted.push((source, message.to_owned()));
                return Ok(());
            }
        }
        let message = format!("{source}: {}", listing_text(&shown));
        let whole = format!("{source}: {}", listing_text(error.strip_prefix("1:").unwrap_or(&error)));
        let cause = match error.strip_prefix("1:") {
            Some(build) => bounded_listing(&match diagnosis(stranded_lines(current, db, configured, root), build.to_owned()) {
                cause if cause.starts_with("1:") => cause,
                cause => format!("1:{cause}"),
            }),
            None => shown,
        };
        self.keep_fatal(source, message, whole, cause);
        Ok(())
    }
}
