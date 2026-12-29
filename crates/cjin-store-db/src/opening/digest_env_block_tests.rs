// codechi:test zut
use super::digest_env_block;
use ccsrv_db::persistence_kit::{
    StorageRow,
    TypedValue::{self, Blob, Int, Null, Text},
};
use ccsrv_db::DbError;
use cjin_rows::Row;

const LEGACY: &str = r#"[["env","VARIABLE","abc"],["file","source","-"],["env","ABSENT","-"],["env","VARIABLE","abc"]]"#;
const UNSET_TOO: &str = r#"[["env","VARIABLE","ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"],["file","source","-"],["env","ABSENT","unset"],["env","VARIABLE","ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"]]"#;
const ABSENT_KEPT: &str = r#"[["env","VARIABLE","ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"],["file","source","-"],["env","ABSENT","-"],["env","VARIABLE","ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"]]"#;

type Outcome = Result<Option<TypedValue>, String>;

fn text_and_blob() -> ([(&'static str, TypedValue, fn(&str) -> TypedValue); 2], Vec<Row>) {
    let variants: [(&str, TypedValue, fn(&str) -> TypedValue); 2] = [
        ("text", Text(LEGACY.into()), |written| Text(written.into())),
        ("a UTF-8 blob", Blob(LEGACY.as_bytes().to_vec()), |written| Blob(written.as_bytes().to_vec())),
    ];
    let rows = vec![
        Row::new("env", "VARIABLE", "abc"),
        Row::new("file", "source", "-"),
        Row::new("env", "ABSENT", "-"),
        Row::new("env", "VARIABLE", "abc"),
    ];
    (variants, rows)
}

fn block(value: Option<TypedValue>) -> StorageRow {
    StorageRow::new(value.map(|value| ("rows".to_string(), value)).into_iter().collect())
}

fn digested(value: Option<TypedValue>, normalize_absent: bool) -> (Outcome, Vec<Vec<Row>>) {
    let mut seen = vec![];
    let outcome = digest_env_block(&block(value), "rows", normalize_absent, |rows| {
        seen.push(rows.to_vec());
        Ok(())
    });
    (outcome.unwrap(), seen)
}

#[test]
fn only_env_values_are_digested_in_the_stored_variant_and_the_original_rows_are_handed_over_once() {
    let (variants, original) = text_and_blob();
    for (label, value, stored_as) in variants {
        for (normalize_absent, written) in [(true, UNSET_TOO), (false, ABSENT_KEPT)] {
            let (outcome, seen) = digested(Some(value.clone()), normalize_absent);
            assert_eq!(outcome, Ok(Some(stored_as(written))), "{label}, {normalize_absent}");
            assert_eq!(seen, [original.clone()], "{label}, {normalize_absent}");
        }
    }
}

#[test]
fn a_block_with_nothing_to_rewrite_is_left_and_not_handed_over() {
    for (label, text, normalize_absent) in [
        ("no env rows", r#"[["file","source","content"]]"#, true),
        ("only an absence that is kept", r#"[["env","ABSENT","-"]]"#, false),
        ("no rows", "[]", true),
    ] {
        let (outcome, seen) = digested(Some(Text(text.into())), normalize_absent);
        assert_eq!(outcome, Ok(None), "{label}");
        assert!(seen.is_empty(), "{label}");
    }
}

#[test]
fn rows_that_are_missing_or_unreadable_give_their_reason() {
    for (label, value, reason) in [
        ("no cell", None, "it has no rows"),
        ("a null", Some(Null), "it has no rows"),
        ("a number", Some(Int(7)), "its rows cannot be read"),
        ("a blob that is not UTF-8", Some(Blob(vec![0xff])), "its rows cannot be read"),
        ("text that is not rows", Some(Text("not rows".into())), "its rows cannot be decoded"),
        ("a UTF-8 blob that is not rows", Some(Blob(vec![0])), "its rows cannot be read"),
    ] {
        let (outcome, seen) = digested(value, true);
        assert_eq!(outcome, Err(reason.to_string()), "{label}");
        assert!(seen.is_empty(), "{label}");
    }
}

#[test]
fn a_failed_notice_fails_the_whole_call() {
    let row = block(Some(Text(LEGACY.into())));
    let outcome = digest_env_block(&row, "rows", true, |_| Err(DbError::Backend("no owner".into())));
    assert!(matches!(outcome, Err(DbError::Backend(reason)) if reason == "no owner"));
}
