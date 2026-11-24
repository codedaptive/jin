use ccvcslib::VcsError;

use super::EntriesError;

#[test]
fn display_says_what_failed_for_each_variant() {
    assert_eq!(EntriesError::Git("git ls-tree: exit 128".into()).to_string(), "git failed: git ls-tree: exit 128");
    assert_eq!(
        EntriesError::BadOutput("ls-tree record without a tab".into()).to_string(),
        "unexpected git output: ls-tree record without a tab"
    );
    assert_eq!(EntriesError::NotUtf8Path("src/a\u{fffd}.rs".into()).to_string(), "path is not UTF-8: src/a\u{fffd}.rs");
}

#[test]
fn a_vcs_error_is_git_with_its_words() {
    let rows = [
        (VcsError::Failed("not a revision id".into()), "not a revision id"),
        (VcsError::Unavailable, "version control unavailable"),
        (VcsError::NotAWorkingCopy, "not a working copy"),
    ];
    for (error, message) in rows {
        assert_eq!(EntriesError::from(error.clone()), EntriesError::Git(message.into()), "{error:?}");
    }
}

#[test]
fn is_a_std_error() {
    let error: Box<dyn std::error::Error> = Box::new(EntriesError::Git("x".into()));
    assert_eq!(error.to_string(), "git failed: x");
}
