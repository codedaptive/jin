//! build_id_of: the build id from what the build script found. Shared with `build.rs` through `#[path]`, so it names
//! nothing from this crate.
use receipts::sha256_hex;

/// The build id (D-jin-signing-skip (a) 1):
/// - `head` set and `changes` empty: the tree is clean, the id is `head`, the full commit;
/// - `head` set and `changes` not empty: `<head>+<h12>`, h12 the first 12 hex of the SHA-256 of `changes` (the
///   working tree's diff against HEAD and the untracked files under `crates/`);
/// - no `head` (no git, or git failed): `packaged` when it is set and not empty (the release step's
///   `CCJIN_BUILD_COMMIT`), else `src+<h12>` over `sources()` (the sources and `Cargo.lock`), read only then.
pub fn build_id_of(
    head: Option<&str>,
    changes: &[u8],
    packaged: Option<&str>,
    sources: impl FnOnce() -> Vec<u8>,
) -> String {
    match (head, packaged.filter(|value| !value.is_empty())) {
        (Some(head), _) if changes.is_empty() => head.to_owned(),
        (Some(head), _) => format!("{head}+{}", h12(changes)),
        (None, Some(packaged)) => packaged.to_owned(),
        (None, None) => format!("src+{}", h12(&sources())),
    }
}

fn h12(bytes: &[u8]) -> String {
    sha256_hex(bytes)[..12].to_owned()
}
