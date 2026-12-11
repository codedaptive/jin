use crate::machine_cpu::MachineCpu;

pub(crate) fn read_machine_cpu() -> Option<MachineCpu> {
    #[cfg(target_os = "linux")]
    {
        crate::linux::read_stat_cpu::read_stat_cpu()
    }
    #[cfg(target_os = "macos")]
    {
        crate::macos::read_host_cpu::read_host_cpu()
    }
    #[cfg(windows)]
    {
        crate::windows::read_system_times::read_system_times()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
    {
        None
    }
}
