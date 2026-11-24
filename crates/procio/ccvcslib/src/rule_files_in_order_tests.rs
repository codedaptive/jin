use crate::rule_files_in_order::rule_files_in_order;
use crate::VcsError;
use std::path::PathBuf;

#[test]
fn exclude_precedes_all_configured_files() {
    assert_eq!(
        rule_files_in_order(
            Some(PathBuf::from("/r/wt/.git/info/exclude")),
            Ok(vec![PathBuf::from("/home/user/ignore"), PathBuf::from("relative/ignore")])
        ),
        Ok(vec![
            PathBuf::from("/r/wt/.git/info/exclude"),
            PathBuf::from("/home/user/ignore"),
            PathBuf::from("relative/ignore")
        ])
    );
}

#[test]
fn configured_files_remain_in_order_without_exclude() {
    assert_eq!(
        rule_files_in_order(None, Ok(vec![PathBuf::from("/first"), PathBuf::from("/second")])),
        Ok(vec![PathBuf::from("/first"), PathBuf::from("/second")])
    );
}

#[test]
fn no_files_produces_an_empty_list() {
    assert_eq!(rule_files_in_order(None, Ok(vec![])), Ok(vec![]));
}

#[test]
fn exclude_alone_is_returned_when_configured_files_are_empty() {
    assert_eq!(
        rule_files_in_order(Some(PathBuf::from("/r/.git/info/exclude")), Ok(vec![])),
        Ok(vec![PathBuf::from("/r/.git/info/exclude")])
    );
}

#[test]
fn exclude_is_kept_when_config_fails() {
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable, VcsError::Failed("config failed".into())] {
        assert_eq!(
            rule_files_in_order(Some(PathBuf::from("/r/.git/info/exclude")), Err(error)),
            Ok(vec![PathBuf::from("/r/.git/info/exclude")])
        );
    }
}

#[test]
fn config_error_is_preserved_without_exclude() {
    assert_eq!(rule_files_in_order(None, Err(VcsError::NotAWorkingCopy)), Err(VcsError::NotAWorkingCopy));
    assert_eq!(rule_files_in_order(None, Err(VcsError::Unavailable)), Err(VcsError::Unavailable));
    assert_eq!(
        rule_files_in_order(None, Err(VcsError::Failed("config failed".into()))),
        Err(VcsError::Failed("config failed".into()))
    );
}
