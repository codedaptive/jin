// codechi:test zit
mod support;

use ccsrv_db::OpenMode::{ReadOnly, Write};
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{Inventories, Observations, Paths, RegistrationIndex, SavedRun};
use cjin_store_db::{open_store, Database};
use support::{run, to_older};

fn cases(check: impl Fn(&Database, bool, bool, bool) -> Result<(), String>) {
    let mut failed = Vec::new();
    for version in [2, 3, 4] {
        for (case, statements, inventory_first, groups, inventory, rows) in [
            ("nothing gone", vec![], false, true, true, true),
            ("gap", vec!["UPDATE input_blocks SET id = 1"], false, false, false, false),
            ("undecodable", vec!["UPDATE input_blocks SET data = 'not json'"], false, false, false, false),
            ("damaged suffix", vec!["INSERT INTO input_blocks(id, data) SELECT 1, 'not json'"], false, true, true, true),
            ("run and group prefix", vec![
                "INSERT INTO input_blocks(id, data) SELECT 1, 'not json'",
                "UPDATE input_blocks SET data = json_remove(data, '$[3]') WHERE id = 0",
            ], false, true, false, true),
            ("inventory prefix", vec![
                "INSERT INTO input_blocks(id, data) SELECT 1, 'not json'",
                "UPDATE input_blocks SET data = json_remove(data, '$[3]', '$[2]', '$[1]') WHERE id = 0",
            ], true, false, true, false),
        ] {
            let dir = tempfile::tempdir().unwrap();
            let db = open_store(dir.path(), "proof", Write).unwrap();
            let save_inventory = || db.save_inventory_needing(
                "source", "inventory-key", &[Row::new(WT, "inventory", "i")],
                &["listed".into()], &["ignored".into()], None,
            ).unwrap();
            if inventory_first { save_inventory(); }
            db.save_run(&SavedRun {
                group: Some(("g", "v", &[Row::new(WT, "member", "m")])),
                ..run("k", "pass", &[Row::new(GROUP, "g", "v"), Row::new(WT, "run", "r")])
            }).unwrap();
            if !inventory_first { save_inventory(); }
            drop(db);
            to_older(dir.path(), version, case, &statements);
            let db = open_store(dir.path(), "proof", ReadOnly).unwrap();
            if let Err(error) = check(&db, groups, inventory, rows) {
                failed.push(format!("version {version}, {case}: {error}"));
            }
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}

#[test]
fn groups_of_reads_the_gapless_decodable_prefix() {
    cases(|db, present, _, _| {
        let actual = db.groups_of(&[("g".into(), "v".into())])?;
        let expected = if present { Some(vec![Row::new(WT, "member", "m")]) } else { None };
        let found = actual.get(&("g".into(), "v".into())).cloned();
        if found != expected { return Err(format!("groups_of: {found:?}, expected {expected:?}")); }
        Ok(())
    });
}

#[test]
fn inventories_of_reads_the_gapless_decodable_prefix() {
    cases(|db, _, present, _| {
        let actual: Vec<_> = db.inventories_of("source")?.into_iter().map(|inv|
            (inv.key, inv.rows, inv.tests, inv.ignored, inv.needs_features)
        ).collect();
        let expected = if present {
            vec![("inventory-key".into(), vec![Row::new(WT, "inventory", "i")], vec!["listed".into()], vec!["ignored".into()], None)]
        } else { vec![] };
        if actual != expected { return Err(format!("inventories_of: {actual:?}, expected {expected:?}")); }
        Ok(())
    });
}

#[test]
fn rows_of_reads_the_gapless_decodable_prefix() {
    cases(|db, _, _, present| {
        let actual = db.rows_of("a", "k")?;
        let expected = if present { vec![Row::new(GROUP, "g", "v"), Row::new(WT, "run", "r")] } else { vec![] };
        if actual != expected { return Err(format!("rows_of: {actual:?}, expected {expected:?}")); }
        Ok(())
    });
}
