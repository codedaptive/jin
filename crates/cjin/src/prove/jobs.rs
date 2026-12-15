//! Choose the recording width once per invocation.

/// Recording defaults to one worker and accepts requests up to every available core.
pub(super) fn jobs(record: bool) -> Result<usize, String> {
    if !record {
        return Ok(1);
    }
    match std::env::var_os("CJIN_RECORD_JOBS") {
        None => Ok(1),
        Some(value) => value.to_str().and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .map(|n| n.min(std::thread::available_parallelism().map_or(1, usize::from)))
            .ok_or_else(|| "4:CJIN_RECORD_JOBS must be a positive integer.".into()),
    }
}
