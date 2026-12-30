use super::{directory_hint, DirectoryHint, Vnode};
use std::path::Path;

#[test]
fn revoke_names_only_a_known_watch() {
    assert_eq!(
        directory_hint(Vnode::Revoke, Some(Path::new("/repo/src"))),
        Some(DirectoryHint::Lost(Some("/repo/src".into()))),
    );
    assert_eq!(directory_hint(Vnode::Revoke, None), Some(DirectoryHint::Lost(None)));
}
