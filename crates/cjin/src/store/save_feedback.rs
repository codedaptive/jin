//! Recording inefficient-test feedback once per kind and set of tests.

use super::predicates::{keys, now_ms, values};
use ccsrv_db::Db;
use sha2::{Digest, Sha256};

/// Stores the feedback as a finding whose id is the hash of its kind and tests, so the same feedback is kept once.
pub fn save_feedback(db: &Db, kind: &str, tests: &[String], message: &str) -> Result<(), String> {
    let joined = tests.join("\n");
    let digest = Sha256::digest(format!("{kind}\n{joined}").as_bytes());
    let id: String = digest.iter().take(12).map(|b| format!("{b:02x}")).collect();
    db.write(|store| {
        let row = values(&[("id", &id), ("kind", kind), ("test", ""), ("files", &joined), ("message", message)], &[("time", now_ms())]);
        store.upsert("findings", row, &keys(&["id"])).map(|_| ()).map_err(Db::kit)
    })
    .map_err(|e| e.to_string())
}
