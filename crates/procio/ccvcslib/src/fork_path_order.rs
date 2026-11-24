//! `fork_path_order`: the order the fork's checkpoint dirty hash sorts its paths in.

use std::cmp::Ordering;

/// `a` and `b` decoded as lossy UTF-8 and compared by UTF-16 code units (JS `<` on strings, which puts an astral
/// character before a high BMP one, unlike UTF-8 byte order); names that decode alike (possible only when one is not
/// valid UTF-8) by their raw bytes (`Buffer.compare`). The fork's entry sort (4fdda779
/// src/extensions/host/fresh/checkpoint.ts:220).
pub(crate) fn fork_path_order(a: &[u8], b: &[u8]) -> Ordering {
    String::from_utf8_lossy(a)
        .encode_utf16()
        .cmp(String::from_utf8_lossy(b).encode_utf16())
        .then_with(|| a.cmp(b))
}
