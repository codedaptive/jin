use super::process_started;

#[test]
fn start_is_stable_for_this_process_and_unknown_for_an_impossible_pid() {
    let pid = std::process::id();
    let start = process_started(pid);
    assert_eq!(start.is_some(), cfg!(any(target_os = "linux", target_os = "macos", windows)));
    assert_eq!(process_started(pid), start);
    assert_eq!(process_started(u32::MAX), None);
}
