use std::fs::Metadata;
use std::os::windows::fs::MetadataExt;

const REPARSE_POINT: u32 = 0x400;

pub(crate) fn is_link(meta: &Metadata) -> bool {
    meta.file_attributes() & REPARSE_POINT != 0
}
