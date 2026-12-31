use super::MissingStore;
use cjin_store::ReadOnlyRefusal;
use store_memory::Memory;

#[test]
fn unless_refused_by_latch_and_error() {
    let fault = "4:a write reached a store Jin opened read-only and the store refused it (save_runs).\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (row, latched, error, expected, other_called) in [
        ("ok", false, None, Ok(7), false),
        ("raw refusal", false, Some(ReadOnlyRefusal::new("save_runs").to_string()), Err(fault.to_string()), false),
        ("tool fault refusal", false, Some(fault.to_string()), Err(fault.to_string()), false),
        ("other error", false, Some("4:disk full".to_string()), Ok(9), true),
        ("latched", true, Some("4:disk full".to_string()), Ok(2), false),
    ] {
        let memory = Memory::default();
        let store = MissingStore::new(&memory);
        if latched {
            assert!(store.unless_refused(0, || Err(ReadOnlyRefusal::new("save_runs").to_string()), |_, s| Ok(s)).is_err(), "{row}");
        }
        let mut called = 0;
        let mut other = false;
        let result = store.unless_refused(2, || { called += 1; error.clone().map_or(Ok(7), Err) }, |_, _| { other = true; Ok(9) });
        assert_eq!(result, expected, "{row}");
        assert_eq!(called, if latched { 0 } else { 1 }, "{row}");
        assert_eq!(other, other_called, "{row}");
        let mut again = 0;
        let second = store.unless_refused(3, || { again += 1; Err(ReadOnlyRefusal::new("save_runs").to_string()) }, |_, s| Ok(s));
        let refused_before = latched || matches!(expected, Err(_));
        assert_eq!((second.is_ok(), again), if refused_before { (true, 0) } else { (false, 1) }, "{row}");
    }
}
