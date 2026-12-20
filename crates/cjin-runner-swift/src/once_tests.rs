// codechi:test zut
use super::once;
use std::sync::Mutex;

#[test]
fn once_keeps_the_first_value_per_key() {
    for (keys, poison, first, expected, calls) in [
        (["A", "A", "A"], false, Ok(10), [Ok(10), Ok(10), Ok(10)], 1),
        (["A", "B", "A"], false, Ok(10), [Ok(10), Ok(20), Ok(10)], 2),
        (["A", "A", "A"], true, Ok(10), [Ok(10), Ok(10), Ok(10)], 1),
        (["A", "A", "A"], false, Err("failed"), [Err("failed"), Ok(20), Ok(20)], 2),
    ] {
        let memo = Mutex::default();
        if poison {
            let _ = std::panic::catch_unwind(|| {
                let _guard = memo.lock().unwrap();
                panic!("poison");
            });
            assert!(memo.is_poisoned());
        }
        let mut count = 0;
        let answers = keys.map(|key| once(&memo, key, || {
            count += 1;
            if count == 1 { first } else { Ok(count * 10) }
        }));
        assert_eq!((answers, count), (expected, calls), "{keys:?} poison={poison}");
    }
}
