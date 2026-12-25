// codechi:test zut
use super::cut_short::cut_short;
use cjin_ting::NotReady;
use std::collections::BTreeSet;

type Row = (
    &'static str,
    &'static [&'static str],
    bool,
    &'static [&'static str],
    bool,
    &'static str,
);

#[test]
fn cut_short_lists_leaves_and_names() {
    let cases: &[Row] = &[
        (
            "window ran out before an answer",
            &[],
            false,
            &["overlay"],
            true,
            "ccting grep did not answer for the mentions of overlay before the window ran out",
        ),
        (
            "one leaf",
            &["top.rs"],
            false,
            &["overlay"],
            false,
            "ccting grep cut its answer short at top.rs for the mentions of overlay",
        ),
        (
            "leaves sorted",
            &["b/2.rs", "a/1.rs"],
            false,
            &["overlay"],
            false,
            "ccting grep cut its answer short at a/1.rs, b/2.rs for the mentions of overlay",
        ),
        (
            "empty leaf",
            &[""],
            false,
            &["overlay"],
            false,
            "ccting grep cut its answer short at . for the mentions of overlay",
        ),
        (
            "names sorted and deduplicated",
            &["top.rs"],
            false,
            &["underlay", "overlay", "underlay"],
            false,
            "ccting grep cut its answer short at top.rs for the mentions of overlay, underlay",
        ),
        (
            "declarations",
            &["top.rs"],
            true,
            &["overlay"],
            false,
            "ccting grep cut its answer short at top.rs for the declarations of overlay",
        ),
        (
            "partial",
            &["b/2.rs"],
            false,
            &["overlay"],
            true,
            "ccting grep cut its answer short at b/2.rs for the mentions of overlay; the window ran out, so the list may be partial",
        ),
    ];
    let mut failures = Vec::new();
    for &(name, leaves, declarations, names, partial, expected) in cases {
        let result = std::panic::catch_unwind(|| {
            let leaves: BTreeSet<String> = leaves.iter().map(|leaf| (*leaf).to_string()).collect();
            let names: Vec<String> = names.iter().map(|name| (*name).to_string()).collect();
            assert_eq!(cut_short(&leaves, declarations, &names, partial), NotReady::CutShort(expected.to_string()), "{name}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
