use std::os::fd::RawFd;

pub fn pipe_id(fd: RawFd) -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        use std::os::unix::fs::{FileTypeExt, MetadataExt};
        let meta = std::fs::metadata(format!("/proc/self/fd/{fd}")).ok()?;
        meta.file_type().is_fifo().then(|| meta.ino())
    }
    #[cfg(target_os = "macos")]
    {
        let pid = i32::try_from(std::process::id()).ok()?;
        let (_, peer) = crate::macos::pipe_info::pipe_info(pid, fd)?;
        (peer != 0).then_some(peer)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = fd;
        None
    }
}
