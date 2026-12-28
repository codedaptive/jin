// codechi:test zut
use crate::unseen_entry::unseen_entry;
use procio::{Unseen, UnseenWhy::{ReadLost, TracerCannotStart}};

#[test]
fn formats_unseen_program_and_reason() {
    for (program, why, fault, expected) in [
        (
            "/usr/bin/python3",
            TracerCannotStart(Some("could not make the trace folder: Not a directory (os error 20)".into())),
            Some("could not read the tracer's pipe: Broken pipe (os error 32)"),
            "/usr/bin/python3 (TracerCannotStart: could not make the trace folder: Not a directory (os error 20))",
        ),
        (
            "/usr/bin/python3", TracerCannotStart(None),
            Some("could not read the tracer's pipe: Broken pipe (os error 32)"),
            "/usr/bin/python3 (TracerCannotStart: could not read the tracer's pipe: Broken pipe (os error 32))",
        ),
        ("/usr/bin/python3", TracerCannotStart(None), None, "/usr/bin/python3 (TracerCannotStart)"),
        ("/bin/sh", ReadLost, Some("pipe broke"), "/bin/sh (ReadLost)"),
    ] {
        assert_eq!(unseen_entry(&Unseen { program: program.into(), why }, fault), expected);
    }
}
