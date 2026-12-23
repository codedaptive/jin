use crate::{bounded_listing::bounded_listing, diagnosis::diagnosis, gone_files::gone_files, Refused};
use cjin_rows::Row;
use cjin_store::Store;

impl Refused {
    pub(crate) fn refuse_fatal(
        &mut self, source: String, error: String, db: &dyn Store, current: &dyn Fn(&Row) -> String,
    ) -> Result<(), String> {
        if error.starts_with("4:") && (cjin_runner::stop_requested()
            || cjin_runner::deadline().is_some_and(|end| std::time::Instant::now() >= end)) {
            return Err(bounded_listing(&error));
        }
        self.failed.push(source.clone());
        let shown = bounded_listing(&error);
        if let Some(message) = shown.strip_prefix("4:").filter(|message| cjin_cases::ToolFault::from_text(message).is_some()) {
            self.faulted.push((source, message.to_owned()));
            return Ok(());
        }
        self.messages.push(format!("{source}: {}", listing_text(&shown)));
        self.whole.push(format!("{source}: {}", listing_text(&error)));
        let cause = match error.strip_prefix("1:") {
            Some(build) => bounded_listing(&match diagnosis(gone_files(current, db, &db.inventories_of(&source)?), build.to_owned()) {
                cause if cause.starts_with("1:") => cause,
                cause => format!("1:{cause}"),
            }),
            None => shown,
        };
        self.fatal.get_or_insert_with(|| listing_cause(cause));
        Ok(())
    }
}

fn listing_text(text: &str) -> &str {
    text.strip_prefix("3:").or_else(|| text.strip_prefix("4:")).unwrap_or(text)
}

fn listing_cause(cause: String) -> String {
    if cause.starts_with("1:") {
        return cause;
    }
    let text = listing_text(&cause);
    if cjin_cases::ToolFault::from_text(text).is_some() {
        format!("4:{text}")
    } else {
        format!("1:{text}")
    }
}
