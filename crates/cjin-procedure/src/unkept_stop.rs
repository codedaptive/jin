pub(crate) const NOT_KEPT: &str = "What finished is not kept.";

pub(crate) fn unkept_stop(line: &str) -> String {
    let line = line.replace("because Jin was told to stop", "when Jin was told to stop");
    let line = line.trim_end();
    let end = if line.ends_with('.') { "" } else { "." };
    format!("{line}{end} {NOT_KEPT}")
}
