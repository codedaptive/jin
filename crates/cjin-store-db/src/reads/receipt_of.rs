use super::decode_states::decode_states;
use super::list_cell::list_cell;
use crate::calls::readable_call::TypedRow;
use ccsrv_db::persistence_kit::StorageRow;
use cjin_store::{Receipt, States};

pub(crate) fn receipt_of(row: &StorageRow, state: &StorageRow) -> Result<Receipt, String> {
    let node = row.text_in("node", "node");
    let level = row.text_in("level", "level");
    let code = row.text_in("code", "code");
    let tests = list_cell(row, "tests", "tests", |text| serde_json::from_str(text));
    let children = list_cell(row, "children", "children", |text| serde_json::from_str(text));
    let complete = state.int_in("complete", "complete flag").and_then(|flag| match flag {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err("its complete flag cannot be read".to_owned()),
    });
    match (node, level, code, tests, children, decode_states(state), complete) {
        (Ok(node), Ok(level), Ok(code), Ok(tests), Ok(children), Ok(States { files, outside }), Ok(complete)) => {
            Ok(Receipt { node: node.into(), level: level.into(), code: code.into(), tests, children, files, outside, complete })
        }
        (node, level, code, tests, children, states, complete) => Err([
            node.err(), level.err(), code.err(), tests.err(), children.err(), states.err(), complete.err(),
        ].into_iter().flatten().collect::<Vec<_>>().join("; ")),
    }
}

#[cfg(test)]
#[path = "receipt_of_tests.rs"]
mod tests;
