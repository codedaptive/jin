// codechi:test zut
use super::*;

#[test]
fn cached() {
    let mut memo = HashMap::new();
    for (root, answer) in [("a", Ok("rustc 1")), ("b", Ok("rustc 2")), ("c", Err("unavailable"))] {
        let expected = answer.map(String::from).map_err(|error| StepFault::from(String::from(error)));
        let mut asks = 0;
        let first = super::cached(&mut memo, root, |a| &mut a.rustc, || {
            asks += 1;
            expected.clone()
        });
        assert_eq!(asks, 1, "{root}");
        assert_eq!(first, expected, "{root}");
        assert_eq!(super::cached(&mut memo, root, |a| &mut a.rustc, || panic!("{root}")), expected);
    }
}
