// codechi:test zit
use super::LegacyLen;
use crate::predicates::values;
use ccsrv_db::{Db, OpenMode};
use cjin_rows::Row;

#[test]
fn rows_caches_the_gapless_decodable_prefix() {
    let first_dir = tempfile::tempdir().unwrap();
    let first = crate::open_store(first_dir.path(), "a", OpenMode::Write).unwrap();
    first.0.write(|store| {
        for (id, data) in [
            (0, r#"[["wt","a","1"],["wt","b","2"]]"#),
            (1, "not json"),
            (2, r#"[["wt","d","4"]]"#),
        ] {
            store.insert("input_blocks", values(&[("data", data)], &[("id", id)])).map_err(Db::kit)?;
        }
        Ok(())
    }).unwrap();
    let second_dir = tempfile::tempdir().unwrap();
    let second = crate::open_store(second_dir.path(), "b", OpenMode::Write).unwrap();
    let mut legacy = LegacyLen::default();
    assert_eq!(first.0.read(|store| legacy.rows(store)).unwrap(), [Row::new("wt", "a", "1"), Row::new("wt", "b", "2")]);
    assert_eq!(second.0.read(|store| legacy.rows(store)).unwrap(), [Row::new("wt", "a", "1"), Row::new("wt", "b", "2")]);
}
