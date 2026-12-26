use cjin_store::{counted, Counted, Observation, Unusable};
use std::collections::HashMap;

pub(super) fn live_counted<'a>(
    rows: impl IntoIterator<Item = &'a Observation>,
    output: impl Fn(&str) -> Result<Option<String>, String>,
) -> Result<Counted<'a>, String> {
    let (mut live, mut outputs) = (Vec::new(), HashMap::new());
    for row in rows {
        match output(&row.id) {
            Ok(None) => continue,
            Err(e) if Unusable::of(&e).is_some() => return Err(e),
            read => {
                outputs.insert(row.id.as_str(), read);
                live.push(row);
            }
        }
    }
    counted(live, |id| outputs[id].clone())
}
