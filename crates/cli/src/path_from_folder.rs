//! path_from_folder: a path from the repository's top, written from the folder ccjin ran in.

/// `path` written relative to `folder`, both '/'-separated and from the repository's top (`folder` is "" at the top):
/// the leading components they share are dropped, then one `..` stands for each component of `folder` left over,
/// then the rest of `path` follows. Components are compared whole, so "subway" is not under "sub". "." when the two
/// name the same place. Pure text: nothing on disk is read.
pub(crate) fn path_from_folder(path: &str, folder: &str) -> String {
    let path: Vec<&str> = path.split('/').filter(|part| !part.is_empty()).collect();
    let folder: Vec<&str> = folder.split('/').filter(|part| !part.is_empty()).collect();
    let shared = path.iter().zip(&folder).take_while(|(a, b)| a == b).count();
    let parts: Vec<&str> =
        std::iter::repeat_n("..", folder.len() - shared).chain(path[shared..].iter().copied()).collect();
    if parts.is_empty() {
        return ".".to_string();
    }
    parts.join("/")
}
