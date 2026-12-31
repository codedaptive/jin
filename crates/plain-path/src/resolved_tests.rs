use super::resolved;
use crate::scratch::absent;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

#[test]
fn resolved_follows_the_last_link_and_preserves_the_first_unresolved_part() {
    let lookup = |path: &Path| match path.to_str().unwrap() {
        "alias/link" => Ok(PathBuf::from("target")),
        "alias" => Ok(PathBuf::from("real")),
        "alias/denied" => Err(ErrorKind::PermissionDenied.into()),
        _ => Err(ErrorKind::NotFound.into()),
    };
    for (name, expected, unresolved) in [
        ("alias/link", "target", false),
        ("alias/gone/file", "real/gone/file", false),
        ("alias/denied", "real/denied", true),
        ("alias/denied/tail//file", "real/denied/tail//file", true),
    ] {
        let (path, failed) = resolved(Path::new(name), absent, lookup, |_| Ok::<_, ()>(())).unwrap();
        assert_eq!(path.as_os_str(), expected, "{name}");
        assert_eq!(failed, unresolved, "{name}");
    }
}
