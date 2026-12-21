// codechi:test zit
mod support;

use ccsrv_db::OpenMode;
use cjin_rows::{Row, GROUP, WT};
use cjin_store::{HeldTest, Holder, Live, Prune, Receipt, SavedRun, Store, KEPT_CODES};
use cjin_store_db::{open_store, store_path};
use rusqlite::{params, Connection};
use store_memory::Memory;
use support::{prune, run};

fn with_store(database: bool, check: impl FnOnce(&dyn Store, Option<&Connection>)) {
    if database {
        let dir = tempfile::tempdir().unwrap();
        let store = open_store(dir.path(), "proof", OpenMode::Write).unwrap();
        let sql = Connection::open(store_path(dir.path(), "proof")).unwrap();
        check(&store, Some(&sql));
    } else {
        check(&Memory::default(), None);
    }
}

fn prune_with(store: &dyn Store, all: bool, request: &Prune) {
    if all { store.prune_all(request).unwrap(); } else { store.prune(request).unwrap(); }
}

fn stamp(sql: Option<&Connection>, table: &str, key: &str, time: usize) {
    if let Some(sql) = sql {
        sql.execute(&format!("UPDATE {table} SET time=?1 WHERE key=?2"), params![i64::try_from(time).unwrap(), key]).unwrap();
    }
}

fn digest(sql: &Connection, scope: &str, owner: &str, key: &str) -> String {
    sql.query_row("SELECT digest FROM input_links WHERE scope=?1 AND owner=?2 AND key=?3", params![scope, owner, key], |r| r.get(0)).unwrap()
}

fn count(sql: &Connection, query: &str, value: &str) -> i64 {
    sql.query_row(query, [value], |r| r.get(0)).unwrap()
}

fn listing_case(database: bool, all: bool, held: &str) {
    with_store(database, |store, sql| {
        let holder = Holder { folder: "/work/live".into(), commit: Some("head".into()), results: vec![], receipts: vec![] };
        if held == "read" {
            store.save_inventory("source", "key-0", &[Row::new(WT, "old", "h")], &[], &[]).unwrap();
            stamp(sql, "inventory", "key-0", 0);
            let call = store.start_call(1, 1).unwrap();
            store.close_call(call, None).unwrap();
        }
        let call = store.start_call(2, 2).unwrap();
        if held == "read" {
            assert_eq!(store.inventories_of("source").unwrap().len(), 1);
        } else {
            store.save_inventory("source", "key-0", &[Row::new(WT, "old", "h")], &[], &[]).unwrap();
            stamp(sql, "inventory", "key-0", 0);
        }
        let old_digest = sql.map(|s| digest(s, "inventory", "source", "key-0"));
        store.close_call(call, if held == "none" { None } else { Some(&holder) }).unwrap();
        for i in 1..=KEPT_CODES {
            let key = format!("key-{i}");
            store.save_inventory("source", &key, &[Row::new(WT, &key, "h")], &[], &[]).unwrap();
            stamp(sql, "inventory", &key, i);
        }
        let request = Prune { live: Some(Live { folders: vec![holder.folder], commits: vec![] }), ..prune() };
        prune_with(store, all, &request);
        let listings = store.inventories_of("source").unwrap();
        assert_eq!(listings.iter().any(|v| v.key == "key-0"), held != "none");
        assert_eq!(listings.len(), KEPT_CODES + usize::from(held != "none"));
        if let (Some(sql), Some(digest)) = (sql, old_digest) {
            let expected = i64::from(held != "none");
            assert_eq!(count(sql, "SELECT count(*) FROM input_links WHERE digest=?1", &digest), expected);
            assert_eq!(count(sql, "SELECT count(*) FROM input_sets WHERE digest=?1", &digest), expected);
        }
    });
}

macro_rules! listing_rows {
    ($(($name:ident, $db:expr, $all:expr, $held:expr)),* $(,)?) => { $(
        #[test] fn $name() { listing_case($db, $all, $held); }
    )* };
}
listing_rows!(
    (listing_prune_memory_unheld, false, false, "none"),
    (listing_prune_db_unheld, true, false, "none"),
    (listing_prune_all_memory_unheld, false, true, "none"),
    (listing_prune_all_db_unheld, true, true, "none"),
    (listing_prune_memory_saved, false, false, "saved"),
    (listing_prune_db_saved, true, false, "saved"),
    (listing_prune_all_memory_saved, false, true, "saved"),
    (listing_prune_all_db_saved, true, true, "saved"),
    (listing_prune_memory_read, false, false, "read"),
    (listing_prune_db_read, true, false, "read"),
    (listing_prune_all_memory_read, false, true, "read"),
    (listing_prune_all_db_read, true, true, "read"),
);

fn held_pages_case(database: bool, all: bool) {
    with_store(database, |store, sql| {
        let holder = Holder { folder: "/work/live".into(), commit: None, results: vec![], receipts: vec![] };
        let call = store.start_call(1, 1).unwrap();
        for i in 0..60 {
            if i == 30 { store.close_call(call, Some(&holder)).unwrap(); }
            let key = format!("key-{i}");
            store.save_inventory("source", &key, &[Row::new(WT, &key, "h")], &[], &[]).unwrap();
            stamp(sql, "inventory", &key, i);
        }
        let request = Prune { live: Some(Live { folders: vec![holder.folder], commits: vec![] }), ..prune() };
        prune_with(store, all, &request);
        if !all {
            if let Some(sql) = sql {
                let cursor = || sql.query_row::<i64, _, _>("SELECT count(*) FROM prune_cursor", [], |r| r.get(0)).unwrap();
                for _ in 0..100 {
                    if cursor() == 0 { break; }
                    store.prune(&request).unwrap();
                }
                assert_eq!(cursor(), 0);
            }
        }
        let retained: std::collections::BTreeSet<_> = store.inventories_of("source").unwrap()
            .into_iter().map(|v| v.key).collect();
        let expected: std::collections::BTreeSet<_> = (0..30).chain(60 - KEPT_CODES..60)
            .map(|i| format!("key-{i}")).collect();
        assert_eq!(retained.len(), KEPT_CODES + 30);
        assert_eq!(retained, expected);
    });
}

macro_rules! held_pages_rows {
    ($(($name:ident, $db:expr, $all:expr)),* $(,)?) => { $(
        #[test] fn $name() { held_pages_case($db, $all); }
    )* };
}
held_pages_rows!(
    (prune_listing_held_pages_memory_prune, false, false),
    (prune_listing_held_pages_db_prune, true, false),
    (prune_listing_held_pages_memory_prune_all, false, true),
    (prune_listing_held_pages_db_prune_all, true, true),
);

fn result_case(database: bool, all: bool, shared: &str) {
    with_store(database, |store, sql| {
        let rows = [Row::new(WT, "shared-input", "h")];
        let id = store.save_run(&run("key-0", "pass", &rows)).unwrap();
        stamp(sql, "registrations", "key-0", 0);
        let old_digest = sql.map(|s| digest(s, "test", "a", "key-0"));
        match shared {
            "result" => { store.save_run(&SavedRun { test: "other", ..run("other-key", "pass", &rows) }).unwrap(); }
            "receipt" => {
                let receipt = Receipt::new("node".into(), "zut".into(), "code".into(), Default::default(), Default::default(),
                    vec![HeldTest { test: "a".into(), result: id.clone(), outcome: "pass".into() }], vec![]).unwrap();
                store.save_receipt(&receipt).unwrap();
            }
            "group" => {
                let group_rows = [Row::new(GROUP, "group", "version")];
                store.save_run(&SavedRun { test: "other", group: Some(("group", "version", &rows)), ..run("other-key", "pass", &group_rows) }).unwrap();
            }
            _ => {}
        }
        for i in 1..=KEPT_CODES {
            let key = format!("key-{i}");
            store.save_run(&run(&key, "pass", &[Row::new(WT, &key, "h")])).unwrap();
            stamp(sql, "registrations", &key, i);
        }
        prune_with(store, all, &prune());
        let kept_by_receipt = shared == "receipt";
        assert_eq!(store.output_for(&id).unwrap().is_some(), kept_by_receipt);
        assert_eq!(store.rows_of("a", "key-0").unwrap(), if kept_by_receipt { rows.to_vec() } else { vec![] });
        if let (Some(sql), Some(digest)) = (sql, old_digest) {
            assert_eq!(count(sql, "SELECT count(*) FROM input_links WHERE scope='test' AND owner='a' AND digest=?1", &digest), i64::from(kept_by_receipt));
            assert_eq!(count(sql, "SELECT count(*) FROM input_sets WHERE digest=?1", &digest), i64::from(shared != "none"));
        }
        if shared == "result" { assert_eq!(store.rows_of("other", "other-key").unwrap(), rows); }
        if shared == "group" { assert_eq!(store.groups_of(&[("group".into(), "version".into())]).unwrap().get(&("group".into(), "version".into())), Some(&rows.to_vec())); }
    });
}

macro_rules! result_rows {
    ($(($name:ident, $db:expr, $all:expr, $shared:expr)),* $(,)?) => { $(
        #[test] fn $name() { result_case($db, $all, $shared); }
    )* };
}
result_rows!(
    (result_prune_memory_gone, false, false, "none"),
    (result_prune_db_gone, true, false, "none"),
    (result_prune_all_memory_gone, false, true, "none"),
    (result_prune_all_db_gone, true, true, "none"),
    (result_prune_memory_shared_result, false, false, "result"),
    (result_prune_db_shared_result, true, false, "result"),
    (result_prune_memory_receipt, false, false, "receipt"),
    (result_prune_db_receipt, true, false, "receipt"),
    (result_prune_memory_group, false, false, "group"),
    (result_prune_db_group, true, false, "group"),
    (result_prune_all_memory_shared_result, false, true, "result"),
    (result_prune_all_db_shared_result, true, true, "result"),
    (result_prune_all_memory_receipt, false, true, "receipt"),
    (result_prune_all_db_receipt, true, true, "receipt"),
    (result_prune_all_memory_group, false, true, "group"),
    (result_prune_all_db_group, true, true, "group"),
);

fn size_case(database: bool, all: bool, listing: bool) {
    with_store(database, |store, sql| {
        if let Some(sql) = sql {
            let sets: i64 = sql.query_row("SELECT count(*) FROM input_sets", [], |r| r.get(0)).unwrap();
            assert_eq!(sets, 0);
        }
        for i in 0..50 {
            let key = format!("key-{i}");
            let rows = [Row::new(WT, &key, "h")];
            if listing {
                store.save_inventory("source", &key, &rows, &[], &[]).unwrap();
                stamp(sql, "inventory", &key, i);
            } else {
                store.save_run(&run(&key, "pass", &rows)).unwrap();
                stamp(sql, "registrations", &key, i);
            }
        }
        prune_with(store, all, &prune());
        let expected: std::collections::BTreeSet<_> = (50 - KEPT_CODES..50).map(|i| format!("key-{i}")).collect();
        let retained: std::collections::BTreeSet<_> = if listing {
            store.inventories_of("source").unwrap().into_iter().map(|v| v.key).collect()
        } else {
            (0..50).map(|i| format!("key-{i}"))
                .filter(|key| !store.rows_of("a", key).unwrap().is_empty()).collect()
        };
        assert_eq!(retained, expected);
        if let Some(sql) = sql {
            let scope = if listing { "inventory" } else { "test" };
            let owner = if listing { "source" } else { "a" };
            let linked: i64 = sql.query_row("SELECT count(DISTINCT digest) FROM input_links WHERE scope=?1 AND owner=?2", params![scope, owner], |r| r.get(0)).unwrap();
            let sets: i64 = sql.query_row("SELECT count(*) FROM input_sets", [], |r| r.get(0)).unwrap();
            assert_eq!(usize::try_from(linked).unwrap(), KEPT_CODES);
            assert_eq!(usize::try_from(sets).unwrap(), KEPT_CODES);
        }
    });
}

macro_rules! size_rows {
    ($(($name:ident, $db:expr, $all:expr, $listing:expr)),* $(,)?) => { $(
        #[test] fn $name() { size_case($db, $all, $listing); }
    )* };
}
size_rows!(
    (size_results_memory_prune, false, false, false),
    (size_results_db_prune, true, false, false),
    (size_results_memory_prune_all, false, true, false),
    (size_results_db_prune_all, true, true, false),
    (size_listings_memory_prune, false, false, true),
    (size_listings_db_prune, true, false, true),
    (size_listings_memory_prune_all, false, true, true),
    (size_listings_db_prune_all, true, true, true),
);

fn no_scan(query: &str, values: &[&str]) {
    with_store(true, |_, sql| {
        let sql = sql.unwrap();
        let mut statement = sql.prepare(&format!("EXPLAIN QUERY PLAN {query}")).unwrap();
        let details: Vec<String> = statement.query_map(rusqlite::params_from_iter(values), |row| row.get(3))
            .unwrap().map(Result::unwrap).collect();
        assert!(!details.is_empty(), "{query}");
        for detail in details {
            assert!(!detail.starts_with("SCAN"), "{query}: {detail}");
        }
    });
}

macro_rules! no_scan_rows {
    ($(($name:ident, $query:expr, $values:expr)),* $(,)?) => { $(
        #[test] fn $name() { no_scan($query, $values); }
    )* };
}
no_scan_rows!(
    (no_scan_groups_member, "SELECT * FROM \"groups\" WHERE (\"kind\" = ? AND \"member\" = ?)", &["wt", "file"]),
    (no_scan_groups_member_hash, "SELECT * FROM \"groups\" WHERE (\"kind\" = ? AND \"member\" = ? AND \"member_hash\" = ?)", &["wt", "file", "hash"]),
    (no_scan_paths, "SELECT * FROM \"paths\" WHERE (\"kind\" = ? AND \"name\" = ?)", &["wt", "file"]),
    (no_scan_paths_hash, "SELECT * FROM \"paths\" WHERE (\"kind\" = ? AND \"name\" = ? AND \"hash\" = ?)", &["wt", "file", "hash"]),
    (no_scan_input_rows, "SELECT \"position\" FROM \"input_rows\" WHERE (\"kind\" = ? AND \"name\" = ?)", &["wt", "file"]),
    (no_scan_input_rows_hash, "SELECT \"position\" FROM \"input_rows\" WHERE (\"kind\" = ? AND \"name\" = ? AND \"hash\" = ?)", &["wt", "file", "hash"]),
    (no_scan_input_members, "SELECT \"digest\" FROM \"input_members\" WHERE \"position\" IN (?, ?)", &["1", "2"]),
    (no_scan_input_links_digest, "SELECT \"scope\", \"owner\", \"key\" FROM \"input_links\" WHERE \"digest\" IN (?, ?)", &["first", "second"]),
    (no_scan_registrations, "SELECT * FROM \"registrations\" WHERE \"test\" = ?", &["test"]),
    (no_scan_registration_rows, "SELECT * FROM \"registration_rows\" WHERE \"test\" = ?", &["test"]),
    (no_scan_input_links_owner, "SELECT * FROM \"input_links\" WHERE (\"scope\" = ? AND \"owner\" = ?)", &["test", "test"]),
    (no_scan_input_links_key, "SELECT * FROM \"input_links\" WHERE (\"scope\" = ? AND \"owner\" = ? AND \"key\" = ?)", &["inventory", "source", "key"]),
    (no_scan_inventory_source, "SELECT \"key\", \"time\" FROM \"inventory\" WHERE \"source\" = ?", &["source"]),
    (prune_listing_no_scan_next_source, "SELECT \"source\" FROM \"inventory\" WHERE \"source\" > ? ORDER BY \"source\" ASC LIMIT 1", &["source"]),
    (prune_listing_no_scan_page, &format!("SELECT \"key\" FROM \"inventory\" WHERE \"source\" = ? ORDER BY \"time\" DESC, \"key\" ASC LIMIT 25 OFFSET {KEPT_CODES}"), &["source"]),
    (no_scan_holds, "SELECT * FROM \"holds\" WHERE (\"what\" = ? AND \"id\" IN (?, ?))", &["inventory", "first", "second"]),
);
