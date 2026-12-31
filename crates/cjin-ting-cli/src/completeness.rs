use crate::{part::part, reasons::reasons};
use cjin_ting::NotReady;
use serde_json::Value;

pub(crate) fn completeness(status: &Value) -> Result<(), (NotReady, Vec<String>)> {
    if let Some(value) = status.get("completeness").filter(|value| value["complete"] != true) {
        return Err((
            NotReady::Incomplete(reasons(status).unwrap_or_else(|| format!("completeness: {value}"))),
            vec![match value.get("complete") {
                Some(complete) => part("completeness.complete", complete),
                None => part("completeness", value),
            }],
        ));
    }
    Ok(())
}
