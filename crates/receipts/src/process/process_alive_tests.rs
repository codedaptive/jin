use super::process_alive;

#[test]
fn this_process_is_alive() {
    assert!(process_alive(std::process::id()));
}

#[test]
fn pid_zero_is_never_alive() {
    assert!(!process_alive(0));
}

#[test]
fn a_pid_no_system_hands_out_is_not_alive() {
    assert!(!process_alive(i32::MAX as u32));
}

#[test]
fn a_pid_past_i32_max_is_not_alive() {
    // As a pid_t it would be negative: kill would signal a process group, or with u32::MAX (-1) every process.
    assert!(!process_alive(u32::MAX));
    assert!(!process_alive(i32::MAX as u32 + 1));
}

#[cfg(unix)]
#[test]
fn a_process_of_another_user_is_alive() {
    // Pid 1 (init or launchd) always runs and belongs to root: kill answers EPERM to anyone else, which is alive.
    assert!(process_alive(1));
}
