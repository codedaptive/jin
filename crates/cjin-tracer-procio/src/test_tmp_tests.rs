// codechi:test zut
use crate::test_tmp::claimed;
use std::io::{Error, ErrorKind};

#[test]
fn claimed_is_true_only_for_a_folder_this_call_made() {
    for (created, expected) in [
        (Ok(()), Ok(true)),
        (Err(ErrorKind::AlreadyExists), Ok(false)),
        (Err(ErrorKind::PermissionDenied), Err(ErrorKind::PermissionDenied)),
        (Err(ErrorKind::NotFound), Err(ErrorKind::NotFound)),
    ] {
        let got = claimed(created.map_err(Error::from)).map_err(|error| error.kind());
        assert_eq!(got, expected, "{created:?}");
    }
}
