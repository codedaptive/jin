use crate::{kept_line, told_stop_line};

pub fn told_not_kept_line(ended: usize) -> String {
    kept_line(&told_stop_line(ended), false)
}
