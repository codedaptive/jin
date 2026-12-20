// codechi:test zut
use super::{during_look, IN_LOOK};
use std::cell::Cell;

#[test]
fn during_look_holds_the_flag_only_inside_and_restores_it() {
    let in_look = || IN_LOOK.with(Cell::get);
    assert!(!in_look());
    let inside = during_look(|| (in_look(), during_look(in_look), in_look()));
    assert_eq!(inside, (true, true, true));
    assert!(!in_look());
    let unwound = std::panic::catch_unwind(|| during_look(|| panic!("look ended early")));
    assert!(unwound.is_err());
    assert!(!in_look());
}
