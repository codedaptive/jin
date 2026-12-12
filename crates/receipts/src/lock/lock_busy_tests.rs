use super::lock_busy;

#[test]
fn probes_without_keeping_the_lock() {
    for held in [false, true] {
        let owner = tempfile::NamedTempFile::new().unwrap();
        let probe = owner.reopen().unwrap();
        if held {
            owner.as_file().try_lock().unwrap();
        }
        assert_eq!(lock_busy(&probe).unwrap(), held, "held={held}");
        if !held {
            owner.as_file().try_lock().unwrap();
        }
    }
}
