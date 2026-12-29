use std::ffi::OsString;

pub(crate) fn caller_home(var: &dyn Fn(&str) -> Option<OsString>, windows: bool) -> Option<OsString> {
    var(cjin_cases::home_var(windows))
}
