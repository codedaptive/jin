use super::{only_receipt_id, write_file, World};

#[test]
fn no_receipt_gives_empty() {
    let w = World::new();
    assert_eq!(only_receipt_id(&w.root, "demo"), "");
}

#[test]
fn one_receipt_gives_its_id() {
    let w = World::new();
    write_file(&w.root, "validation/jin/demo/0123456789abcdef.json", "{}");
    write_file(&w.root, "validation/jin/other/fedcba9876543210.json", "{}");
    assert_eq!(only_receipt_id(&w.root, "demo"), "0123456789abcdef");
}

#[test]
fn two_receipts_give_empty() {
    let w = World::new();
    write_file(&w.root, "validation/jin/demo/aaaaaaaaaaaaaaaa.json", "{}");
    write_file(&w.root, "validation/jin/demo/bbbbbbbbbbbbbbbb.json", "{}");
    assert_eq!(only_receipt_id(&w.root, "demo"), "");
}
