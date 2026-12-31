// codechi:test zut
use crate::built_from_unit::built_from_unit;
use crate::call_store::fixture::with_read_only_reads;
use cjin_rows::{registration_key, Row};

#[test]
fn read_only() {
    for case in ["keep_places", "keep_built_from"] {
        with_read_only_reads(Ok(None), |cargo| {
            let rows = vec![Row::new("wt", "sample/src/lib.rs", "source-hash")];
            let store = cargo.reads.unwrap();
            if case == "keep_places" {
                assert_eq!(cargo.keep_places("sample", &[], &rows), Ok(()), "{case}");
                let key = registration_key(&rows);
                assert_eq!(cargo.store.build_reads(store, "placed:sample", &key), Some(rows), "{case}");
                assert_eq!(cargo.store.build_reads(store, "placed:sample", "key"),
                    Some(vec![Row::new("key", &key, "")]), "{case}: index");
            } else {
                cargo.keep_built_from("sample", "harness", &rows);
                assert_eq!(cargo.store.build_reads(store, &built_from_unit("sample"), "harness"), Some(rows), "{case}");
            }
        });
    }
}
