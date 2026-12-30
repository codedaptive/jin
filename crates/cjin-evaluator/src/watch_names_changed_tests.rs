use super::watch_names_changed;
use cjin_rows::RunEvidence;
use std::collections::BTreeSet;
use std::path::PathBuf;

macro_rules! cases {
    ($( $name:ident: ($created:expr, $removed:expr, $unresolved:expr, $observed:expr, $without:expr, $own:expr, $changed:expr) ),* $(,)?) => {
        $(#[test]
        fn $name() {
            let paths = |names: &[&str]| names.iter().map(PathBuf::from).collect::<BTreeSet<_>>();
            let evidence = RunEvidence {
                created: paths($created),
                removed: paths($removed),
                unresolved: paths($unresolved),
                ..Default::default()
            };
            let spellings = [PathBuf::from("/repo/src"), PathBuf::from("/alias/src")];
            assert_eq!(watch_names_changed(&spellings, &evidence, "listed", $observed, |own| {
                assert_eq!(*own, paths($own));
                $without.to_string()
            }), $changed);
        })*
    };
}

cases! {
    same_listing: (&[], &[], &[], "listed", "unused", &[], false),
    own_created: (&["/repo/src/own"], &[], &[], "different", "listed", &["/repo/src/own"], false),
    alias_created: (&["/alias/src/own"], &[], &[], "different", "listed", &["/repo/src/own"], false),
    own_removed: (&[], &["/repo/src/gone"], &[], "different", "different", &["/repo/src/gone"], true),
    extra_name: (&["/repo/src/own"], &[], &[], "different", "other", &["/repo/src/own"], true),
    no_evidence: (&[], &[], &[], "different", "unused", &[], true),
    other_folder: (&["/repo/other/own"], &[], &[], "different", "unused", &[], true),
    unresolved: (&["/repo/src/own"], &[], &["/repo/src/own"], "different", "unused", &[], true),
}
