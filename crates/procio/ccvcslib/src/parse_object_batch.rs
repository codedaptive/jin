//! `parse_object_batch`: the objects `git cat-file --batch` printed, in the order asked for.

use super::VcsError;

/// The contents of `count` objects from `git cat-file --batch`, in the order they were asked for: each record is
/// `<id> SP <type> SP <size> LF <size bytes> LF`. The size says where the content ends, so content may hold LF or
/// NUL. A `<id> missing` record, a short or malformed one, or more or fewer than `count` records is Failed.
pub(crate) fn parse_object_batch(stdout: &[u8], count: usize) -> Result<Vec<Vec<u8>>, VcsError> {
    let mut rest = stdout;
    let mut contents = Vec::with_capacity(count);
    for _ in 0..count {
        let (content, after) = object(rest)?;
        contents.push(content.to_vec());
        rest = after;
    }
    if !rest.is_empty() {
        return Err(bad(&format!("printed more than {count} objects")));
    }
    Ok(contents)
}

/// One record's content and the bytes after it.
fn object(bytes: &[u8]) -> Result<(&[u8], &[u8]), VcsError> {
    let end = bytes.iter().position(|byte| *byte == b'\n').ok_or_else(|| bad("a record without a header line"))?;
    let header = String::from_utf8_lossy(&bytes[..end]);
    let [_id, _kind, size] = header.split(' ').collect::<Vec<_>>()[..] else {
        return Err(bad(&format!("header {header:?}")));
    };
    let size: usize = size.parse().map_err(|_| bad(&format!("header {header:?}")))?;
    let body = &bytes[end + 1..];
    match body.get(size) {
        Some(b'\n') => Ok((&body[..size], &body[size + 1..])),
        _ => Err(bad(&format!("object shorter than its header {header:?} says"))),
    }
}

/// Failed naming what in cat-file's answer could not be read.
fn bad(what: &str) -> VcsError {
    VcsError::Failed(format!("cat-file: {what}").into())
}
