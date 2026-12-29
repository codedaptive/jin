use std::fs::File;
use std::path::Path;

#[path = "../../../tracelib/macos/keeps_out.rs"]
mod keeps_out;

pub(crate) fn system_protects(path: &Path) -> bool {
    File::open(path).is_ok_and(|file| keeps_out::keeps_out(path, &file))
}
