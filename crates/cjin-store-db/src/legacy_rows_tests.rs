// codechi:test zit
use super::legacy_rows;
use crate::predicates::values;
use ccsrv_db::{Db, OpenMode};
use cjin_rows::Row;

#[test]
fn only_the_gapless_decodable_prefix_supplies_positions() {
    let first = r#"[["wt","a","1"],["wt","b","2"]]"#;
    let next = r#"[["wt","c","3"]]"#;
    let prefix = vec![Row::new("wt", "a", "1"), Row::new("wt", "b", "2")];
    for (case, blocks, expected) in [
        ("gapless", vec![(1, next), (0, first)], vec![Row::new("wt", "a", "1"), Row::new("wt", "b", "2"), Row::new("wt", "c", "3")]),
        ("gap", vec![(0, first), (2, next)], prefix.clone()),
        ("damaged", vec![(0, first), (1, "bad"), (2, next)], prefix),
        ("empty", vec![], vec![]),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let db = crate::open_store(dir.path(), "x", OpenMode::Write).unwrap();
        db.0.write(|store| {
            for (id, data) in blocks {
                store.insert("input_blocks", values(&[("data", data)], &[("id", id)])).map_err(Db::kit)?;
            }
            Ok(())
        }).unwrap();
        assert_eq!(db.0.read(legacy_rows).unwrap(), expected, "{case}");
    }
}
