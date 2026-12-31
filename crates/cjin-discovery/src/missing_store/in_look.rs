use std::cell::Cell;

pub fn in_look() -> bool {
    super::during_look::IN_LOOK.with(Cell::get)
}
