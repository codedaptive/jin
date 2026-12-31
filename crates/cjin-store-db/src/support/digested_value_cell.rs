use ccsrv_db::persistence_kit::TypedValue;
use cjin_rows::{env_digest, ABSENT};

pub(crate) fn digested_value_cell(cell: &TypedValue) -> Option<TypedValue> {
    let bytes: &[u8] = match cell {
        TypedValue::Text(value) => value.as_bytes(),
        TypedValue::Blob(bytes) => bytes,
        _ => return None,
    };
    present_value(bytes).map(|value| TypedValue::Text(env_digest(Some(value))))
}

fn present_value(bytes: &[u8]) -> Option<&[u8]> {
    (bytes != ABSENT.as_bytes()).then_some(bytes)
}
