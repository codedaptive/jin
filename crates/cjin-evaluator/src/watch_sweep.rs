use std::path::Path;

pub fn sweep_marks(parent: &Path, sweep: fn(&Path, &str, usize)) {
    sweep(parent, "jin-mark-", 4);
}
