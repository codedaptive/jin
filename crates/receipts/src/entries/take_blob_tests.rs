use std::collections::BTreeMap;

use super::take_blob;

#[test]
fn each_use_gets_the_bytes_copied_before_the_last_and_moved_at_it() {
    let mut held: BTreeMap<String, Vec<u8>> = [("x".to_owned(), b"X".to_vec()), ("y".to_owned(), b"Y".to_vec())].into();
    let mut uses: BTreeMap<&str, usize> = [("x", 2), ("y", 1)].into();
    // Each row: the id taken, the bytes expected, and whether `held` still holds that id afterwards.
    let rows: [(&str, Option<&[u8]>, bool); 5] = [
        ("x", Some(b"X"), true),
        ("y", Some(b"Y"), false),
        ("x", Some(b"X"), false),
        ("x", None, false),
        ("z", None, false),
    ];
    for (step, (id, bytes, still_held)) in rows.into_iter().enumerate() {
        assert_eq!(take_blob(&mut held, &mut uses, id).as_deref(), bytes, "step {step}: {id}");
        assert_eq!(held.contains_key(id), still_held, "step {step}: {id} held");
    }
}
