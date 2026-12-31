pub fn home_var(windows: bool) -> &'static str {
    if windows { "USERPROFILE" } else { "HOME" }
}
