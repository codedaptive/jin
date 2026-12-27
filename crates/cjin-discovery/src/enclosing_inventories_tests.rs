// codechi:test zut
use super::enclosing_inventories;
use cjin_store::Inventories;
use store_memory::Memory;

#[test]
fn enclosing_inventories_rows() {
    let db = Memory::default();
    for (source, key) in [("py:a", "folder"), ("py:", "top"), ("py:a/x.py", "file")] {
        db.save_inventory_needing(source, key, &[], &[], &[], None).unwrap();
    }
    let known = enclosing_inventories(&db, "py", "a/x.py").unwrap();
    assert_eq!(known.into_iter().map(|inv| inv.key).collect::<Vec<_>>(), ["folder", "top"]);
}
