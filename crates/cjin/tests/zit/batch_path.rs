// codechi:test zut
use std::path::Path;

#[test]
fn batch_path_drops_the_verbatim_prefix() {
    for (given, expected) in [
        (r"\\?\C:\Users\me\AppData\Local\Temp\.tmpA1\bin\ccting.cmd", r"C:\Users\me\AppData\Local\Temp\.tmpA1\bin\ccting.cmd"),
        (r"\\?\UNC\server\share\tmp\bin\ccting.cmd", r"\\server\share\tmp\bin\ccting.cmd"),
        (r"C:\plain\bin\ccting.cmd", r"C:\plain\bin\ccting.cmd"),
        ("/tmp/plain/bin/ccting", "/tmp/plain/bin/ccting"),
    ] {
        assert_eq!(crate::scratch_ting::batch_path(Path::new(given)), expected, "{given}");
    }
}
