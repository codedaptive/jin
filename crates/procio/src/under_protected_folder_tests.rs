use std::path::Path;

use crate::under_protected_folder::under_protected_folder;

#[test]
fn under_protected_folder_is_true_under_the_sip_folders_except_usr_local() {
    for (program, expected) in [
        ("/usr/bin/swift", true),
        ("/bin/sh", true),
        ("/sbin/ping", true),
        ("/System/Library/CoreServices/tool", true),
        ("/usr/local/bin/tool", false),
        ("/usr/local", false),
        ("/usr/local/libexec/x", false),
        ("/usr/localfoo/x", true),
        ("/usr/libexec/x", true),
        ("/usr/bin/x", true),
        ("/System/usr/local/x", true),
        ("/binx/a", false),
        ("/usrx/a", false),
        ("/usr/binary/a", true),
        ("/Users/me/bin/sh", false),
        ("bin/sh", false),
    ] {
        assert_eq!(under_protected_folder(Path::new(program)), expected, "{program}");
    }
}
