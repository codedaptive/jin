use crate::tool_fault::tool_fault;

pub(super) fn show_result(args: &[String]) -> Result<Option<&str>, String> {
    if let Some(other) = args.iter().enumerate().find(|(at, arg)| *at > 0 || arg.starts_with('-')).map(|(_, arg)| arg) {
        return Err(tool_fault("usage", "cjin show --help", &format!("show does not take {other}.")));
    }
    Ok(args.first().map(String::as_str))
}
