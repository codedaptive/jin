use super::help::USAGE;

pub(super) fn version_text(version: &str, release: Option<&str>, digest: Option<&str>, with_usage: bool) -> String {
    let build = cjin_rows::jin_build(version, release, digest).unwrap_or_else(|| format!("cjin {version} (unread)"));
    let mut text = format!("{build}\n");
    if with_usage {
        text.push_str(USAGE);
        text.push('\n');
    }
    text
}
