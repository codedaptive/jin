//! file_memory_args: the arguments of one `mootx01 query file_memory` call (spec s16, "How it reaches MOOT").
use crate::savings::utc_rfc3339;

/// The arguments filing one memory for the repository named `repo` (its top folder's name), with its one-line
/// `subject`, its `content` and its event time (`event_time_unix`, written in RFC 3339 UTC), as prose kept private.
pub fn file_memory_args(repo: &str, subject: &str, content: &str, event_time_unix: u64) -> Vec<String> {
    [
        "query",
        "file_memory",
        "--location",
        &format!("ccjin/{repo}"),
        "--subject",
        subject,
        "--content",
        content,
        "--kind",
        "prose",
        "--exportability",
        "private",
        "--event_time",
        &utc_rfc3339(event_time_unix),
    ]
    .map(str::to_owned)
    .to_vec()
}
