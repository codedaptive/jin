//! `is_jj_name`: whether an entry's name is jj's own.

/// Whether `name` is `.jj`, exactly. jj keeps its state in a `.jj` entry, which is never read at any type (file, link
/// or folder), as ccvcslib's ignored-file list skips it.
pub(crate) fn is_jj_name(name: &str) -> bool {
    name == ".jj"
}
