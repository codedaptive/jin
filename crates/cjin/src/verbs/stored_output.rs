use crate::tool_fault::tool_fault;
use cjin_store::Unusable;

pub(super) fn stored_output(id: &str, found: Result<Option<String>, String>) -> Result<String, String> {
    match found {
        Ok(Some(output)) if output.is_empty() || output.ends_with('\n') => Ok(output),
        Ok(Some(output)) => Ok(output + "\n"),
        Ok(None) => Err(tool_fault("usage", "cjin show --help", &format!("show knows no result {id}."))),
        Err(e) if Unusable::of(&e).is_some() => Err(e),
        Err(e) => Err(format!("the stored output of result {id} cannot be read ({e}).")),
    }
}
