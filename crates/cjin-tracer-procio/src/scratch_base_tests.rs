// codechi:test zut
use crate::scratch_base::scratch_base;
use std::path::PathBuf;

#[test]
fn scratch_base_is_the_system_temp_folder_on_windows_and_tmp_on_unix() {
    for (windows, expected) in [
        (true, PathBuf::from(r"C:\Users\ci\AppData\Local\Temp")),
        (false, PathBuf::from("/tmp")),
    ] {
        assert_eq!(scratch_base(windows, || PathBuf::from(r"C:\Users\ci\AppData\Local\Temp")), expected);
    }
}
