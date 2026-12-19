use std::time::Duration;

pub(super) fn walk_timeout(root: &str, limit: Duration) -> String {
    let m = limit.as_nanos().div_ceil(Duration::from_secs(30).as_nanos()).max(1);
    format!(
        "4:the folder walk of {root} was stopped at the {} s deadline, with every process it started.\n\
         tool fault: listing-timeout; slower path: [limits] build = \"{m}m\" in jin.toml",
        limit.as_secs()
    )
}
