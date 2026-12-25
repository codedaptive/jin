// codechi:test zut
use crate::{index_of_top::index_of_top, status_gap::StatusGap};
use cjin_ting::NotReady;
use serde_json::json;
use std::path::Path;

#[test]
fn accepts_only_an_index_of_this_folder() {
    let unknown = NotReady::Incomplete("ccting status gave a state Jin does not know: raw answer".into());
    for (status, expected) in [
        (json!({}), Ok(())),
        (json!({"projectPath": null}), Ok(())),
        (json!({"projectPath": "/no-such-jin/repo"}), Ok(())),
        (json!({"projectPath": "/no-such-jin"}), Err((NotReady::NoIndex, StatusGap::Read))),
        (json!({"projectPath": 7}), Err((unknown, StatusGap::Unread))),
    ] {
        assert_eq!(index_of_top(&status, Path::new("/no-such-jin/repo"), "raw answer"), expected, "{status}");
    }
}
