// codechi:test zut
use super::absent_changed;
use read_regular::PathShape;

#[test]
fn absent_changed_judges_the_final_state_and_asks_ownership_only_of_a_present_path() {
    let rows = [
        (PathShape::Absent, false, false, false),
        (PathShape::Absent, true, false, false),
        (PathShape::Regular, false, true, true),
        (PathShape::Regular, true, false, true),
        (PathShape::Directory, false, true, true),
        (PathShape::Directory, true, false, true),
        (PathShape::Special, true, true, false),
        (PathShape::Unreadable, true, true, false),
    ];
    for (state, own, changed, asks) in rows {
        let mut asked = false;
        let actual = absent_changed(state, || {
            asked = true;
            own
        });
        assert_eq!((actual, asked), (changed, asks), "{state:?}, made by the run: {own}");
    }
}
