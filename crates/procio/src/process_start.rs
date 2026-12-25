use crate::start::Start;

pub(crate) fn process_start(pid: u32) -> Start {
    if pid == 0 || (cfg!(unix) && i32::try_from(pid).is_err()) {
        return Start::Unknown;
    }
    #[cfg(target_os = "linux")]
    {
        crate::linux::start_of::start_of(pid)
    }
    #[cfg(target_os = "macos")]
    {
        match crate::macos::processes::live(pid) {
            Some((born, _)) => born
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(Start::Unknown, |since| Start::At(since.as_nanos())),
            None if crate::macos::gone::gone(pid) => Start::Gone,
            None => Start::Unknown,
        }
    }
    #[cfg(windows)]
    {
        if crate::windows::gone::gone(pid) {
            return Start::Gone;
        }
        crate::windows::process_started::process_started(pid)
            .map_or(Start::Unknown, |started| Start::At(crate::windows::filetime_nanos::filetime_nanos(started)))
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        Start::Unknown
    }
}
