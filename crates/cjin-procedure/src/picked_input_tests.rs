#[test]
fn unplaced_pick() {
    for (file, inputs, expected) in [
        ("pkg/", vec![None, Some(false), Some(true)], true),
        ("pkg/test.rs", vec![Some(true)], false),
        ("pkg/", vec![Some(false), None], false),
        ("pkg/", vec![], false),
    ] {
        assert_eq!(super::unplaced_pick(file, inputs.iter().copied()), expected, "{file} {inputs:?}");
    }
}
