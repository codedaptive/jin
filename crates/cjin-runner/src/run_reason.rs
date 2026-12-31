use cjin_rows::Reason;

pub fn run_reason(clear: bool, code: Option<i32>, signal: Option<i32>, limit: bool) -> Reason {
    match (limit, clear, signal, code) {
        (true, ..) => Reason::Limit,
        (_, true, ..) => Reason::Reported,
        (_, _, Some(n), _) => Reason::Signal(signal_name(n)),
        (_, _, _, Some(c)) if c != 0 => Reason::Exit(c),
        _ => Reason::Unclear,
    }
}

fn signal_name(n: i32) -> String {
    #[cfg(unix)]
    for (number, name) in [
        (libc::SIGSEGV, "SIGSEGV"),
        (libc::SIGABRT, "SIGABRT"),
        (libc::SIGKILL, "SIGKILL"),
        (libc::SIGTERM, "SIGTERM"),
        (libc::SIGBUS, "SIGBUS"),
        (libc::SIGILL, "SIGILL"),
        (libc::SIGFPE, "SIGFPE"),
        (libc::SIGINT, "SIGINT"),
        (libc::SIGHUP, "SIGHUP"),
        (libc::SIGQUIT, "SIGQUIT"),
        (libc::SIGPIPE, "SIGPIPE"),
        (libc::SIGALRM, "SIGALRM"),
        (libc::SIGTRAP, "SIGTRAP"),
        (libc::SIGSYS, "SIGSYS"),
        (libc::SIGUSR1, "SIGUSR1"),
        (libc::SIGUSR2, "SIGUSR2"),
        (libc::SIGXCPU, "SIGXCPU"),
        (libc::SIGXFSZ, "SIGXFSZ"),
    ] {
        if number == n {
            return name.into();
        }
    }
    n.to_string()
}

#[cfg(test)]
#[path = "run_reason_tests.rs"]
mod tests;
