use crate::windows::system_times_busy::system_times_busy;

#[test]
fn system_times_busy_is_kernel_less_idle_plus_user() {
    for (name, idle, kernel, user, expected) in [
        ("kernel time holds idle", 300, 500, 250, Some(450)),
        ("all zero", 0, 0, 0, Some(0)),
        ("kernel below idle", 600, 500, 250, None),
        ("the sum overflows", 0, u64::MAX, 1, None),
    ] {
        assert_eq!(system_times_busy(idle, kernel, user), expected, "{name}");
    }
}
