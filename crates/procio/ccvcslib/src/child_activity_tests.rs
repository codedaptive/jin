use super::ChildActivity;

#[test]
fn readings_compare_by_value() {
    let a = ChildActivity {
        cpu: 7,
        runnable: true,
    };
    let copy = a;
    assert_eq!(copy, a);
    assert_ne!(
        a,
        ChildActivity {
            runnable: false,
            ..a
        }
    );
}
