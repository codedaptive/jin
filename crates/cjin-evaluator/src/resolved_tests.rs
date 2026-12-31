// codechi:test zut
use super::resolved;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

#[test]
fn resolved_gives_the_real_top_or_is_the_internal_fault() {
    let top = Path::new("/given/w");
    let real: Result<PathBuf, String> = Ok(PathBuf::from("/real/w"));
    assert_eq!(resolved(&real, top), Path::new("/real/w"), "resolved top");
    let unresolved: Result<PathBuf, String> = Err("No such file or directory (os error 2)".into());
    let fault = catch_unwind(AssertUnwindSafe(|| resolved(&unresolved, top).to_path_buf()))
        .err()
        .and_then(|payload| payload.downcast_ref::<String>().cloned())
        .unwrap_or_default();
    assert_eq!(
        fault,
        "internal: worktree top /given/w was not resolved before its reads were matched (set_up was not called): No such file or directory (os error 2)",
        "unresolved top"
    );
}
