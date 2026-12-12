use super::with_run_log_line::with_run_log_line;

pub(crate) fn run_log_union_note(gitattributes: Option<&str>) -> Option<String> {
    with_run_log_line(gitattributes.unwrap_or_default())?;
    Some("jin.toml: .gitattributes has no validation/jin/**/runs.log merge=union line: add it after validation/jin/** -diff merge=binary".into())
}
