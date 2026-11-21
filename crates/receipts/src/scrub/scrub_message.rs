use super::{scrub_text, ScrubContext, MESSAGE_LIMIT};

/// What a cut message ends with, so a reader knows there was more.
const CUT_MARK: char = '…';

/// A failing test's message or a reason, safe to share: `scrub_text`, then cut to `MESSAGE_LIMIT` characters (on a
/// character boundary) with `…` after it when it was longer.
pub fn scrub_message(message: &str, ctx: &ScrubContext) -> String {
    let mut text = scrub_text(message, ctx);
    if let Some((cut, _)) = text.char_indices().nth(MESSAGE_LIMIT) {
        text.truncate(cut);
        text.push(CUT_MARK);
    }
    text
}
