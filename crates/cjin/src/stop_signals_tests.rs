use super::stop_signals::install_stop_signals;

#[test]
fn stop_signals_have_handlers() {
    install_stop_signals();
    for signal in [libc::SIGINT, libc::SIGTERM, libc::SIGHUP] {
        // SAFETY: a null action only queries the handler, writing the result into valid sigaction storage.
        let old = unsafe {
            let mut old: libc::sigaction = std::mem::zeroed();
            assert_eq!(libc::sigaction(signal, std::ptr::null(), &mut old), 0, "signal={signal}");
            old
        };
        assert_ne!(old.sa_sigaction, libc::SIG_DFL, "signal={signal}");
        assert_ne!(old.sa_sigaction, libc::SIG_IGN, "signal={signal}");
    }
}
