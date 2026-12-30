use super::{directory_hint, DirectoryHint};
use notify::{event::Flag, Event, EventKind};

#[test]
fn unknown_losses_do_not_name_a_folder() {
    for event in [
        Ok(Event::new(EventKind::Other).set_flag(Flag::Rescan)),
        Err(notify::Error::generic("overflow")),
    ] {
        assert_eq!(directory_hint(event), Some(DirectoryHint::Lost(None)));
    }
}
