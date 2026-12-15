//! Choose the recording width once per invocation.

/// Ordinary proofs and tool changes are serial. Recording defaults to the performance cores; CJIN_RECORD_JOBS sets it
/// anywhere from 1 to every core.
pub(super) fn jobs(record: bool) -> Result<usize, String> {
    if !record {
        return Ok(1);
    }
    let cores = performance_cores().unwrap_or_else(|| std::thread::available_parallelism().map_or(1, usize::from));
    match std::env::var_os("CJIN_RECORD_JOBS") {
        None => Ok(cores),
        Some(value) => value.to_str().and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n > 0)
            .map(|n| n.min(std::thread::available_parallelism().map_or(cores, usize::from)))
            .ok_or_else(|| "4:CJIN_RECORD_JOBS must be a positive integer.".into()),
    }
}

#[cfg(target_os = "macos")]
fn performance_cores() -> Option<usize> {
    unsafe extern "C" {
        fn sysctlbyname(name: *const std::ffi::c_char, old: *mut i32, len: *mut usize,
            new: *const std::ffi::c_void, size: usize) -> i32;
    }
    let mut count = 0;
    let mut len = std::mem::size_of::<i32>();
    // The kernel writes one integer into count and updates len. No value is set.
    let status = unsafe {
        sysctlbyname(c"hw.perflevel0.physicalcpu".as_ptr(), &mut count, &mut len, std::ptr::null(), 0)
    };
    (status == 0 && count > 0).then_some(count as usize)
}

#[cfg(not(target_os = "macos"))]
fn performance_cores() -> Option<usize> {
    None
}
