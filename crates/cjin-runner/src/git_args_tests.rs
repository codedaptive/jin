// codechi:test zut
use super::git_args;

#[test]
fn git_args_mask_url_users_per_argument() {
    for (arg, expected) in [
        ("https://user:secret@host/r", "https://***@host/r"),
        ("ssh://user@host/r", "ssh://***@host/r"),
        ("origin", "origin"),
        ("git@host:r", "git@host:r"),
        ("https://user:p@ss@host/r,ssh://me@other/r", "https://***@host/r,ssh://***@other/r"),
    ] {
        assert_eq!(git_args(&["fetch", arg, "HEAD@{1}"]), format!("fetch {expected} HEAD@{{1}}"));
    }
}
