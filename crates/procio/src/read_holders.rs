use crate::Holder;

pub fn read_holders(pipes: &[u64]) -> Vec<Holder> {
    #[cfg(target_os = "linux")]
    { crate::linux::read_holders::read_holders(pipes) }
    #[cfg(target_os = "macos")]
    { crate::macos::read_holders::read_holders(pipes) }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        let _ = pipes;
        Vec::new()
    }
}
