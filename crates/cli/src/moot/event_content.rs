//! event_content: the content of the memory a call's events are filed as (spec s16, "What a call files").
use super::MootEvent;
use receipts::{scrub_text, ScrubContext};

/// One line per event, joined by newlines with none after the last: `<check> (<level>) at <commit>: <what>`, the
/// level `no level` when the check has none and ` at <commit>` left out when there is no commit (a branch with no
/// commit yet). The check, level and what are scrubbed (`scrub_text` with `scrub`); the commit, HEAD in full, is not,
/// since the scrub takes a 40-digit hex name for a key.
pub fn event_content(events: &[MootEvent], commit: Option<&str>, scrub: &ScrubContext) -> String {
    events
        .iter()
        .map(|e| {
            let check = scrub_text(&format!("{} ({})", e.check, e.level.as_deref().unwrap_or("no level")), scrub);
            let at = commit.map_or(String::new(), |c| format!(" at {c}"));
            format!("{check}{at}: {}", scrub_text(&e.what, scrub))
        })
        .collect::<Vec<_>>()
        .join("\n")
}
