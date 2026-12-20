use crate::tool_fault::tool_fault;

pub(super) fn show_result(args: &[String]) -> Result<(Option<&str>, bool), String> {
    let refused = |word: &str| tool_fault("usage", "cjin show --help", &format!("show does not take {word}."));
    let mut id = None;
    let mut json = false;
    for arg in args {
        match arg.as_str() {
            "--json" if !json => json = true,
            word if id.is_none() && !word.starts_with('-') => id = Some(word),
            other => return Err(refused(other)),
        }
    }
    if json && id.is_none() {
        return Err(refused("--json"));
    }
    Ok((id, json))
}
