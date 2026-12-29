// codechi:test zut
use std::collections::BTreeSet;
use cjin_rows::{Row, WT};

#[test]
fn unreadable_dep_info_is_inputs_not_known() {
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("program");
    std::fs::create_dir(image.with_extension("d")).unwrap();
    let tracked = BTreeSet::from(["folder/one".to_string(), "folder/two".to_string()]);
    crate::call_store::fixture::with_tracked_reads(Ok(None), &tracked, &[], |cargo| {
        let mut gaps = BTreeSet::new();
        let result = cargo.untraced_inputs(&image, dir.path(), dir.path(), true, &mut gaps);
        assert!(result.is_ok(), "{result:?}");
        let rows = result.unwrap();
        for name in &tracked {
            assert!(rows.contains(&Row::new(WT, name.as_str(), "fixed-hash")), "{rows:?}");
        }
        assert_eq!(gaps.len(), 1, "{gaps:?}");
        let note = gaps.first().unwrap();
        assert!(note.contains("(inputs not known)"), "{note}");
        assert!(note.contains(&image.display().to_string()), "{note}");
    });
}
