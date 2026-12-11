use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::traced_run::TracedRun;
use crate::RunSpec;

pub fn run_traced_measured(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    #[cfg(target_os = "macos")]
    return crate::trace::macos::run_traced_macos::run_traced_macos(spec, clean);
    #[cfg(target_os = "linux")]
    return crate::trace::linux::run_traced_linux(spec, clean);
    #[cfg(windows)]
    return crate::trace::windows::run_traced_windows::run_traced_windows(spec, clean);
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    return crate::trace::untraced::untraced(spec, clean);
}
