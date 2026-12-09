use std::ffi::{OsStr, OsString};
use std::path::Path;

use crate::trace::macos::trace_env::trace_env;

#[test]
fn trace_env_puts_the_library_first_and_keeps_the_existing_list() {
    let library = Path::new("/scratch/jin_tracer");
    let reports = Path::new("/scratch/reports");
    for (name, existing, insert) in [
        ("none", None, "/scratch/jin_tracer"),
        ("empty", Some(""), "/scratch/jin_tracer"),
        ("another library follows ours", Some("/opt/other.dylib"), "/scratch/jin_tracer:/opt/other.dylib"),
        ("a list follows ours", Some("/opt/a.dylib:/opt/b.dylib"), "/scratch/jin_tracer:/opt/a.dylib:/opt/b.dylib"),
        ("ours first is kept unchanged", Some("/scratch/jin_tracer:/opt/a.dylib"), "/scratch/jin_tracer:/opt/a.dylib"),
        ("ours alone is kept unchanged", Some("/scratch/jin_tracer"), "/scratch/jin_tracer"),
        ("ours later is still put first", Some("/opt/a.dylib:/scratch/jin_tracer"), "/scratch/jin_tracer:/opt/a.dylib:/scratch/jin_tracer"),
        ("a longer name starting with ours is another library", Some("/scratch/jin_tracer2"), "/scratch/jin_tracer:/scratch/jin_tracer2"),
    ] {
        let expected: Vec<(OsString, OsString)> = vec![
            ("DYLD_INSERT_LIBRARIES".into(), insert.into()),
            ("JIN_TRACE_DIR".into(), "/scratch/reports".into()),
        ];
        assert_eq!(trace_env(library, reports, existing.map(OsStr::new)), expected, "{name}");
    }
}
