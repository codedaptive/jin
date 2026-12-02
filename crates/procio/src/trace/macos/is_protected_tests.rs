use std::path::Path;

use crate::trace::macos::is_protected::is_protected;

#[test]
fn is_protected_is_true_under_the_sip_folders_only() {
    for (program, expected) in [
        ("/usr/bin/swift", true),
        ("/bin/sh", true),
        ("/sbin/ping", true),
        ("/System/Library/CoreServices/tool", true),
        ("/usr/local/bin/tool", false),
        ("/binx/a", false),
        ("/usr/binary/a", false),
        ("/Users/me/bin/sh", false),
        ("bin/sh", false),
    ] {
        assert_eq!(is_protected(Path::new(program)), expected, "{program}");
    }
}
