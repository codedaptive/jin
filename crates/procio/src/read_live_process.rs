use crate::LiveProcess;

#[cfg(target_os = "macos")]
pub fn read_live_process(pid: u32) -> Option<LiveProcess> {
    use std::time::{Duration, UNIX_EPOCH};

    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let size = size_of::<libc::proc_bsdinfo>() as i32;
    // SAFETY: the kernel writes at most size bytes. Only a complete reply is read.
    let n = unsafe { libc::proc_pidinfo(pid as i32, libc::PROC_PIDTBSDINFO, 0, info.as_mut_ptr().cast(), size) };
    if n != size {
        return None;
    }
    // SAFETY: proc_pidinfo initialized the complete proc_bsdinfo above.
    let info = unsafe { info.assume_init() };
    (info.pbi_status != libc::SZOMB).then_some(LiveProcess {
        born: UNIX_EPOCH
            + Duration::from_secs(info.pbi_start_tvsec)
            + Duration::from_micros(info.pbi_start_tvusec),
        parent: info.pbi_ppid,
    })
}

#[cfg(target_os = "linux")]
pub fn read_live_process(pid: u32) -> Option<LiveProcess> {
    use std::sync::OnceLock;
    use std::time::SystemTime;

    static BOOT: OnceLock<SystemTime> = OnceLock::new();
    let boot = match BOOT.get() {
        Some(t) => *t,
        None => {
            let t = crate::linux::parse_boot_time(&std::fs::read_to_string("/proc/stat").ok()?)?;
            let _ = BOOT.set(t);
            *BOOT.get()?
        }
    };
    let bytes = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    crate::linux::parse_proc_start(&String::from_utf8_lossy(&bytes), boot)
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
pub fn read_live_process(_pid: u32) -> Option<LiveProcess> {
    None
}
