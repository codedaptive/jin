#[cfg(target_os = "macos")]
pub(super) fn parent_pid(pid: u32) -> Option<u32> {
    let pid = libc::c_int::try_from(pid).ok()?;
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    let full = read_info(pid, libc::PROC_PIDTBSDINFO, &mut info).then(|| {
        // SAFETY: A full PROC_PIDTBSDINFO result initializes proc_bsdinfo.
        unsafe { info.assume_init() }.pbi_ppid
    });
    super::parent_from_reads::parent_from_reads(full, || {
        let mut short = std::mem::MaybeUninit::<libc::proc_bsdshortinfo>::uninit();
        read_info(pid, libc::PROC_PIDT_SHORTBSDINFO, &mut short).then(|| {
            // SAFETY: A full PROC_PIDT_SHORTBSDINFO result initializes proc_bsdshortinfo.
            unsafe { short.assume_init() }.pbsi_ppid
        })
    })
}

#[cfg(target_os = "macos")]
fn read_info<T>(pid: libc::c_int, flavor: libc::c_int, info: &mut std::mem::MaybeUninit<T>) -> bool {
    let Ok(size) = libc::c_int::try_from(std::mem::size_of::<T>()) else {
        return false;
    };
    // SAFETY: The output buffer is writable for exactly size bytes.
    let read = unsafe { libc::proc_pidinfo(pid, flavor, 0, info.as_mut_ptr().cast(), size) };
    read == size
}

#[cfg(target_os = "linux")]
pub(super) fn parent_pid(pid: u32) -> Option<u32> {
    let bytes = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    let stat = String::from_utf8_lossy(&bytes);
    stat[stat.rfind(')')? + 1..].split_ascii_whitespace().nth(1)?.parse().ok()
}

#[cfg(windows)]
pub(super) fn parent_pid(pid: u32) -> Option<u32> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W, TH32CS_SNAPPROCESS,
    };

    let mut entry = PROCESSENTRY32W {
        dwSize: u32::try_from(std::mem::size_of::<PROCESSENTRY32W>()).ok()?,
        ..Default::default()
    };
    // SAFETY: The process snapshot flag ignores the process id and takes no pointers.
    let snapshot = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    if snapshot == INVALID_HANDLE_VALUE {
        return None;
    }
    // SAFETY: The snapshot is open and entry is writable with dwSize set to its size.
    let mut found = unsafe { Process32FirstW(snapshot, &mut entry) };
    while found != 0 && entry.th32ProcessID != pid {
        // SAFETY: The same snapshot and sized entry remain valid for the next read.
        found = unsafe { Process32NextW(snapshot, &mut entry) };
    }
    // SAFETY: We own the snapshot and never use it after this call.
    unsafe { CloseHandle(snapshot) };
    (found != 0).then_some(entry.th32ParentProcessID)
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
pub(super) fn parent_pid(_: u32) -> Option<u32> {
    None
}
