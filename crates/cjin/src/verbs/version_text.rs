use super::help::USAGE;

pub(super) fn version_text(build: &str, with_usage: bool) -> String {
    let mut text = format!("{build}\n");
    if with_usage {
        text.push_str(USAGE);
        text.push('\n');
    }
    text
}
