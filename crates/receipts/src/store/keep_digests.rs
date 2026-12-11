use std::collections::BTreeMap;
use std::io;
use std::path::Path;

use crate::directory::write_atomic;

use super::layout::DIGESTS;

pub(super) fn keep_digests(base: &Path, id: &str, files: &BTreeMap<String, String>, tmp: &Path) -> io::Result<()> {
    write_atomic(&base.join(DIGESTS).join(format!("{id}.json")), &serde_json::to_vec(files)?, tmp)
}
