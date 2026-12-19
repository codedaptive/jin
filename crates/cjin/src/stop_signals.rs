#[cfg(unix)]
pub(crate) fn install_stop_signals() {
    extern "C" fn handler(_: libc::c_int) {
        cjin_runner::request_stop();
    }

    // SAFETY: sigaction accepts zeroed storage; the C handler only updates an atomic and lives for the process.
    unsafe {
        let mut action: libc::sigaction = std::mem::zeroed();
        action.sa_sigaction = handler as *const () as libc::sighandler_t;
        action.sa_flags = libc::SA_RESTART;
        libc::sigemptyset(&mut action.sa_mask);
        for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
            libc::sigaction(signal, &action, std::ptr::null_mut());
        }
    }
}

#[cfg(windows)]
pub(crate) fn install_stop_signals() {
    use windows_sys::core::BOOL;
    use windows_sys::Win32::Foundation::{FALSE, TRUE};
    use windows_sys::Win32::System::Console::{
        SetConsoleCtrlHandler, CTRL_BREAK_EVENT, CTRL_CLOSE_EVENT, CTRL_C_EVENT,
    };

    extern "system" fn handler(ctrl_type: u32) -> BOOL {
        if !matches!(ctrl_type, CTRL_C_EVENT | CTRL_BREAK_EVENT | CTRL_CLOSE_EVENT) {
            return FALSE;
        }
        cjin_runner::request_stop();
        if ctrl_type == CTRL_CLOSE_EVENT {
            loop {
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        TRUE
    }

    // SAFETY: the callback has the console handler ABI and remains valid for the process lifetime.
    unsafe {
        SetConsoleCtrlHandler(Some(handler), TRUE);
    }
}
