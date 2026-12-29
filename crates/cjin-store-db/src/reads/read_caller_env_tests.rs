use super::blob_digest;
use ccsrv_db::persistence_kit::TypedValue;

#[test]
fn only_a_blob_that_holds_a_value_is_digested() {
    let digest = |hex: &str| Some(TypedValue::Text(hex.into()));
    let looks_digested = "a8100ae6aa1940d0b663bb31cd466142ebbdbd5187131b92d93818987832eb89";
    let rows = [
        (Some(TypedValue::Blob(vec![0xff])), digest(looks_digested)),
        (
            Some(TypedValue::Blob(looks_digested.into())),
            digest("f390eb2d25dcdf302152b7de3f62ddff0ede18c01df70bb6b08b3cb6afa4f88a"),
        ),
        (Some(TypedValue::Blob(b"-".to_vec())), None),
        (Some(TypedValue::Text("-".into())), None),
        (Some(TypedValue::Text(looks_digested.into())), None),
        (Some(TypedValue::Text("raw".into())), None),
        (Some(TypedValue::Int(1)), None),
        (Some(TypedValue::Null), None),
        (None, None),
    ];
    for (cell, expected) in rows {
        assert_eq!(blob_digest(cell.as_ref()), expected, "{cell:?}");
    }
}
