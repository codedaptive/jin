pub(crate) const WINDOWS_TOOL_ENV: [&str; 4] = ["SystemRoot", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"];

pub(crate) fn kept_names(windows: bool, keep: &[String]) -> Vec<std::ffi::OsString> {
    let mut names = vec!["PATH".into()];
    if windows {
        names.extend(WINDOWS_TOOL_ENV.iter().map(|name| (*name).into()));
    }
    names.extend(keep.iter().map(Into::into));
    names
}
