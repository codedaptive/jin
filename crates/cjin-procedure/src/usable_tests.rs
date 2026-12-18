// codechi:test zut
use crate::usable::usable;
use cjin_ting::{Note, Reach};
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn stale_files_and_stopping_notes() {
    let left = BTreeSet::from(["away".to_string()]);
    for (stale, kind, stop) in [
        (vec!["away"], Some("stale"), None),
        (vec!["away", "here"], None, Some("here")),
        (vec![], Some("stale"), Some("stale")),
        (vec![], None, None),
        (vec!["away"], Some("cut-short"), Some("cut-short")),
        (vec!["away", "here"], Some("stale"), Some("count")),
    ] {
        let reach = Reach {
            stale: stale.into_iter().map(String::from).collect(),
            notes: kind.into_iter().map(|k| Note { kind: k.into(), detail: "count".into() }).collect(),
            ..Reach::default()
        };
        let result = usable(Path::new("repo"), &reach, &left);
        if let Some(token) = stop {
            let error = result.unwrap_err();
            assert!(error.contains(token) && error.contains("ccting sync repo"), "{error}");
            assert!(!error.contains("away"), "{error}");
        } else {
            assert_eq!(result, Ok(()), "{reach:?}");
        }
    }
}
