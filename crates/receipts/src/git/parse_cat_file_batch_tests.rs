use super::parse_cat_file_batch;
use crate::entries::EntriesError;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

fn is_bad(result: Result<Vec<Vec<u8>>, EntriesError>) -> bool {
    matches!(result, Err(EntriesError::BadOutput(_)))
}

#[test]
fn content_holding_lf_and_nul_is_read_by_its_size() {
    let mut out = format!("{A} blob 6\n").into_bytes();
    out.extend_from_slice(b"a\nb\0c\n\n");
    assert_eq!(parse_cat_file_batch(&out, 1).unwrap(), vec![b"a\nb\0c\n".to_vec()]);
}

#[test]
fn two_objects_come_back_in_request_order() {
    let out = format!("{A} blob 6\nfirst\n\n{B} blob 0\n\n");
    assert_eq!(parse_cat_file_batch(out.as_bytes(), 2).unwrap(), vec![b"first\n".to_vec(), Vec::new()]);
}

#[test]
fn no_objects_from_no_output() {
    assert_eq!(parse_cat_file_batch(b"", 0).unwrap(), Vec::<Vec<u8>>::new());
}

#[test]
fn a_missing_object_is_bad_output() {
    let out = format!("{A} missing\n");
    assert!(is_bad(parse_cat_file_batch(out.as_bytes(), 1)));
}

#[test]
fn a_short_record_is_bad_output() {
    let out = format!("{A} blob 10\nabc\n");
    assert!(is_bad(parse_cat_file_batch(out.as_bytes(), 1)));
}

#[test]
fn content_not_followed_by_lf_is_bad_output() {
    let out = format!("{A} blob 3\nabcd\n");
    assert!(is_bad(parse_cat_file_batch(out.as_bytes(), 1)));
}

#[test]
fn a_size_that_is_not_a_number_is_bad_output() {
    let out = format!("{A} blob x\nabc\n");
    assert!(is_bad(parse_cat_file_batch(out.as_bytes(), 1)));
}

#[test]
fn fewer_or_more_records_than_asked_is_bad_output() {
    let one = format!("{A} blob 1\nx\n");
    assert!(is_bad(parse_cat_file_batch(one.as_bytes(), 2)));
    assert!(is_bad(parse_cat_file_batch(one.as_bytes(), 0)));
}
