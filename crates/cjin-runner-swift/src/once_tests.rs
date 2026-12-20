// codechi:test zut
use super::once;
use std::sync::Mutex;

#[test]
fn once_keeps_the_first_value_per_key() {
    for (keys, poison, expected, calls) in [
        (["A", "A"], false, [10, 10], 1),
        (["A", "B"], false, [10, 20], 2),
        (["A", "A"], true, [10, 10], 1),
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
            count * 10
        }));
        assert_eq!((answers, count), (expected, calls), "{keys:?} poison={poison}");
    }
}
