pub fn is_ancestor(pid: u32) -> bool {
    let mut current = std::process::id();
    if pid == 0 || pid == current {
        return false;
    }
    let mut seen = std::collections::HashSet::new();
    for _ in 0..1024 {
        if current <= 1 || !seen.insert(current) {
            return false;
        }
        let Some(parent) = parent_pid(current) else {
            return false;
        };
        if parent == pid {
            return true;
        }
        current = parent;
    }
    false
}

#[cfg(target_os = "macos")]
fn parent_pid(pid: u32) -> Option<u32> {
    let pid = libc::c_int::try_from(pid).ok()?;
    let mut info = std::mem::MaybeUninit::<libc::proc_bsdinfo>::uninit();
    if read_info(pid, libc::PROC_PIDTBSDINFO, &mut info) {
        // SAFETY: A full PROC_PIDTBSDINFO result initializes proc_bsdinfo.
        return Some(unsafe { info.assume_init() }.pbi_ppid);
    }
    let mut short = std::mem::MaybeUninit::<libc::proc_bsdshortinfo>::uninit();
    if !read_info(pid, libc::PROC_PIDT_SHORTBSDINFO, &mut short) {
        return None;
    }
    // SAFETY: A full PROC_PIDT_SHORTBSDINFO result initializes proc_bsdshortinfo.
    Some(unsafe { short.assume_init() }.pbsi_ppid)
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
fn parent_pid(pid: u32) -> Option<u32> {
    let bytes = std::fs::read(format!("/proc/{pid}/stat")).ok()?;
    let stat = String::from_utf8_lossy(&bytes);
    stat[stat.rfind(')')? + 1..].split_ascii_whitespace().nth(1)?.parse().ok()
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn parent_pid(_: u32) -> Option<u32> {
    None
}
