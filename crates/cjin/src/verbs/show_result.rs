use crate::tool_fault::tool_fault;

pub(super) fn show_result(args: &[String]) -> Result<Option<&str>, String> {
    let word = match args {
        [] => return Ok(None),
        [first, ..] if first.starts_with('-') => first,
        [id] => return Ok(Some(id)),
        [_, second, ..] => second,
    };
    Err(tool_fault("usage", "cjin show --help", &format!("show does not take {word}.")))
}
