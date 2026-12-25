use crate::{bounded_listing::bounded_listing, Refused};

impl Refused {
    pub(crate) fn record_stop(&mut self, source: String, stop: String, root_message: Option<&str>) {
        let shown = root_message.unwrap_or(&stop);
        self.failed.push(source.clone());
        self.messages.push(format!("{source}: {}", bounded_listing(shown)));
        self.whole.push(format!("{source}: {shown}"));
        self.stopped = Some((source, bounded_listing(&stop)));
    }
}
