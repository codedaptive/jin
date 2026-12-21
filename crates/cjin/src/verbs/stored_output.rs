use crate::tool_fault::tool_fault;
use cjin_store::Unusable;

pub(super) fn stored_output(id: &str, found: Result<Option<String>, String>) -> Result<String, String> {
    match found {
        Ok(Some(mut output)) => {
            let cut = cjin_store::output_cut(&output);
            if !output.is_empty() && !output.ends_with('\n') {
                output.push('\n');
            }
            if let Some(n) = cut {
                output.push_str(&format!(
                    "the stored output of result {id} was cut: {n} characters from its middle are not kept.\n"
                ));
            }
            Ok(output)
        },
        Ok(None) => Err(tool_fault("usage", "cjin show --help", &format!("show knows no result {id}."))),
        Err(e) if Unusable::of(&e).is_some() => Err(e),
        Err(e) => Err(format!("the stored output of result {id} cannot be read ({e}).")),
    }
}
