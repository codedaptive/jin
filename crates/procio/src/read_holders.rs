use crate::Holder;

pub fn read_holders(fds: &[i32]) -> Vec<Holder> {
    #[cfg(target_os = "linux")]
    { crate::linux::read_holders::read_holders(fds) }
    #[cfg(target_os = "macos")]
    { crate::macos::read_holders::read_holders(fds) }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = fds;
        Vec::new()
    }
}
