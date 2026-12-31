use std::fs;
use std::io;
use std::path::Path;

pub(crate) fn probe_other(child: &Path) -> io::Result<()> {
    fs::File::open(child).map(drop)
}
