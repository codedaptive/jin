use crate::calls::readable_call::TypedRow;
use crate::calls::unmet::{unread_input, Unmet};
use crate::support::predicates::all_eq;
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use std::collections::BTreeMap;

pub(super) fn remove_code(
    store: &dyn RowStore, test: &str, key: &str, digests: &mut BTreeMap<String, String>, unread: &mut Vec<Unmet>,
) -> Result<(), DbError> {
    let link = all_eq("input_links", &[("scope", "test"), ("owner", test), ("key", key)]);
    for row in store.query("input_links", Some(&link), &[], Some(1), None).map_err(Db::kit)? {
        match row.text_in("digest", "digest") {
            Ok(digest) => { digests.entry(digest.to_owned()).or_insert_with(|| test.to_owned()); }
            Err(reason) => {
                let identity = ["scope", "owner", "key"].map(|column| row.get(column).cloned());
                unread.push(unread_input("input_links", identity.into(), test, &reason));
            }
        }
    }
    store.delete("input_links", &link).map_err(Db::kit)?;
    let code = [("test", test), ("key", key)];
    store.delete("registrations", &all_eq("registrations", &code)).map_err(Db::kit)?;
    let legacy = all_eq("registration_rows", &code);
    for row in store.query("registration_rows", Some(&legacy), &[], None, None).map_err(Db::kit)? {
        match (row.text_in("kind", "kind"), row.text_in("name", "name"), row.text_in("hash", "hash")) {
            (Ok(kind), Ok(name), Ok(hash)) => {
                let input = [("kind", kind), ("name", name), ("hash", hash), code[0], code[1]];
                store.delete("paths", &all_eq("paths", &input)).map_err(Db::kit)?;
            }
            (kind, name, hash) => {
                let identity = ["test", "key", "kind", "name"].map(|column| row.get(column).cloned());
                let reason = [kind.err(), name.err(), hash.err()].into_iter().flatten().collect::<Vec<_>>().join("; ");
                unread.push(unread_input("registration_rows", identity.into(), test, &reason));
            }
        }
    }
    store.delete("registration_rows", &legacy).map_err(Db::kit)?;
    Ok(())
}
