use std::path::PathBuf;

use super::ScrubContext;

fn context() -> ScrubContext {
    ScrubContext {
        repo_root: PathBuf::from("/work/repo"),
        host_name: "build-box".into(),
        env_values: vec!["s3cret".into(), "token-1".into()],
    }
}

#[test]
fn a_context_holds_its_root_host_and_env_values() {
    let ctx = context();
    assert_eq!(ctx.repo_root, PathBuf::from("/work/repo"));
    assert_eq!(ctx.host_name, "build-box");
    assert_eq!(ctx.env_values, vec!["s3cret".to_owned(), "token-1".to_owned()]);
}

#[test]
fn a_clone_has_the_same_fields_and_changing_it_leaves_the_original() {
    let ctx = context();
    let mut copy = ctx.clone();
    assert_eq!(copy.repo_root, PathBuf::from("/work/repo"));
    assert_eq!(copy.host_name, "build-box");
    assert_eq!(copy.env_values, vec!["s3cret".to_owned(), "token-1".to_owned()]);
    copy.env_values.push("more".into());
    copy.host_name = "other".into();
    assert_eq!(ctx.env_values.len(), 2);
    assert_eq!(ctx.host_name, "build-box");
}

#[test]
fn debug_names_the_type_and_its_fields() {
    let text = format!("{:?}", context());
    assert!(text.starts_with("ScrubContext"), "{text}");
    assert!(text.contains("repo_root"), "{text}");
    assert!(text.contains("host_name: \"build-box\""), "{text}");
    assert!(text.contains("env_values"), "{text}");
}
