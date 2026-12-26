// codechi:test zut
use super::MissingStore;
use cjin_store::Unusable;
use store_memory::Memory;

#[test]
fn save_failed() {
    let unusable = || String::from(Unusable::new("offline"));
    for (case, read, write, failed) in [
        ("both work", Ok(()), Ok(()), false),
        ("the read fails, so the write is skipped", Err(unusable()), Err(unusable()), false),
        ("the write meets an unusable store", Ok(()), Err(unusable()), true),
        ("the write fails plainly", Ok(()), Err("4:disk full".into()), true),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        store.read(|_| read);
        assert!(!store.save_failed(), "{case}");
        assert_eq!(store.write((), |_| write), Ok(()), "{case}");
        assert_eq!(store.save_failed(), failed, "{case}");
    }
}
