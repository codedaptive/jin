// codechi:test zut
use crate::{during_look, in_look};

#[test]
fn during_look_holds_the_flag_only_inside_and_restores_it() {
    assert!(!in_look());
    assert_eq!(during_look(|| (in_look(), during_look(in_look), in_look())), (true, true, true));
    assert!(!in_look());
    assert!(std::panic::catch_unwind(|| during_look(|| panic!("look ended early"))).is_err());
    assert!(!in_look());
}
