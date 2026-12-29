use std::path::Path;

pub(crate) fn is_native_device(path: &Path) -> bool {
    const PREFIX: &[u8] = br"\Device\";
    let head = path.as_os_str().as_encoded_bytes().get(..PREFIX.len());
    head.is_some_and(|head| head.eq_ignore_ascii_case(PREFIX))
}
