use std::fs::Metadata;

#[cfg(unix)]
pub fn special_kind(meta: &Metadata) -> bool {
    use std::os::unix::fs::FileTypeExt;
    let kind = meta.file_type();
    kind.is_fifo() || kind.is_socket() || kind.is_block_device() || kind.is_char_device()
}

#[cfg(not(unix))]
pub fn special_kind(_: &Metadata) -> bool {
    false
}

#[cfg(all(test, unix))]
#[path = "special_kind_tests.rs"]
mod special_kind_tests;
