// codechi:test zut
use crate::ends_runner_only::ends_runner_only;
use cjin_cases::ToolFault;
use std::{io, path::Path};

#[test]
fn only_runner_faults_end_the_runner_alone() {
    let (fault, cause) = ToolFault::no_temp_folder(Path::new("/tmp/x"), &io::Error::other("denied"));
    for (line, expected) in [
        ("4:pytest failed to start".to_owned(), true),
        (ToolFault::new("tool-missing", "install pytest").error("pytest is missing"), true),
        ("1:a build failed".to_owned(), false),
        (ToolFault::store_not_ready().error("store unusable for this call: disk I/O error"), false),
        (fault.error(&cause), false),
        ("ting:Ting failed during the run".to_owned(), false),
    ] {
        assert_eq!(ends_runner_only(&line), expected, "{line}");
    }
}
