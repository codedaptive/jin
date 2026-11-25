use crate::parse_object_batch::parse_object_batch;
use crate::VcsError;

const A: &str = "8baef1b4abc478178b004d62031cf7fe6db6f903";
const B: &str = "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391";

#[test]
fn parse_object_batch_reads_objects_in_request_order() {
    let mut lf_and_nul = format!("{A} blob 6\n").into_bytes();
    lf_and_nul.extend_from_slice(b"a\nb\0c\n\n");
    let rows: Vec<(Vec<u8>, usize, Vec<Vec<u8>>)> = vec![
        (lf_and_nul, 1, vec![b"a\nb\0c\n".to_vec()]),
        (format!("{A} blob 6\nfirst\n\n{B} blob 0\n\n").into_bytes(), 2, vec![b"first\n".to_vec(), Vec::new()]),
        (format!("{A} blob 1\nx\n{A} blob 1\nx\n").into_bytes(), 2, vec![b"x".to_vec(), b"x".to_vec()]),
        (Vec::new(), 0, vec![]),
    ];
    for (out, count, expected) in rows {
        assert_eq!(parse_object_batch(&out, count), Ok(expected), "{:?}", String::from_utf8_lossy(&out));
    }
}

#[test]
fn parse_object_batch_fails_on_missing_short_or_miscounted_records() {
    let one = format!("{A} blob 1\nx\n");
    let rows: Vec<(String, usize)> = vec![
        (format!("{A} missing\n"), 1),
        (format!("{A} ambiguous\n"), 1),
        (format!("{A} blob 10\nabc\n"), 1),
        (format!("{A} blob 3\nabcd\n"), 1),
        (format!("{A} blob x\nabc\n"), 1),
        (format!("{A} blob 3"), 1),
        (one.clone(), 2),
        (one, 0),
    ];
    for (out, count) in rows {
        let result = parse_object_batch(out.as_bytes(), count);
        assert!(matches!(&result, Err(VcsError::Failed(why)) if why.message.starts_with("cat-file: ")), "{out:?} {count}: {result:?}");
    }
}
