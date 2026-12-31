use crate::clean_run::CleanRun;
use crate::measured::Measured;
use crate::traced_run::TracedRun;
use crate::RunSpec;

pub fn run_traced_measured(spec: &RunSpec, clean: &CleanRun) -> Measured<TracedRun> {
    if crate::stop_requested() {
        let run = TracedRun {
            report: crate::not_launched::NOT_LAUNCHED,
            processes: Default::default(),
            read: Default::default(),
            kinds: Default::default(),
            unresolved: Default::default(),
            removed: Default::default(),
            renamed: Default::default(),
            unresolved_removed: Default::default(),
            unresolved_rename_from: Default::default(),
            unresolved_rename_to: Default::default(),
            unseen: vec![],
            #[cfg(target_os = "macos")]
            tool_copies: Default::default(),
        };
        return Measured { run, other_load: None };
    }
    #[cfg(target_os = "macos")]
    return crate::trace::macos::run_traced_macos::run_traced_macos(spec, clean);
    #[cfg(target_os = "linux")]
    return crate::trace::linux::run_traced_linux(spec, clean);
    #[cfg(windows)]
    return crate::trace::windows::run_traced_windows::run_traced_windows(spec, clean);
    #[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
    return crate::trace::untraced::untraced(spec, clean, None);
}
