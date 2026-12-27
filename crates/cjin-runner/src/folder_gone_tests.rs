// codechi:test zut
mod folder_gone {
    use std::io::{Error, ErrorKind};

    use crate::folder_gone::folder_gone;

    #[test]
    fn classifies_folder_errors() {
        for (label, kind, expected) in [
            ("not found", ErrorKind::NotFound, true),
            ("not a directory", ErrorKind::NotADirectory, true),
            ("permission denied", ErrorKind::PermissionDenied, false),
        ] {
            assert_eq!(folder_gone(&Error::from(kind)), expected, "{label}");
        }
    }

    #[cfg(windows)]
    #[test]
    fn invalid_windows_path_is_absent() {
        assert!(folder_gone(&Error::from_raw_os_error(123)), "Windows invalid path");
    }
}
