// codechi:test zut
use super::{Faults, Finding, History, Invocation, PendingTests, Prune, Row};

struct NoPruning;

impl History for NoPruning {
    fn pending_of(&self, _: &[String]) -> Result<PendingTests, String> { unimplemented!() }
    fn save_pending(&self, _: &str, _: &str, _: &[Row]) -> Result<(), String> { unimplemented!() }
    fn clear_pending(&self, _: &[&str]) -> Result<(), String> { unimplemented!() }
    fn update_faults(&self, _: &[&str], _: &Faults) -> Result<Faults, String> { unimplemented!() }
    fn save_findings(&self, _: &[Finding]) -> Result<(), String> { unimplemented!() }
    fn save_invocation(&self, _: &Invocation) -> Result<(), String> { unimplemented!() }
    fn findings(&self) -> Result<Vec<(String, String)>, String> { unimplemented!() }
}

#[test]
fn prune_after_stop() {
    let result = NoPruning.prune_after_stop(&Prune { versions: vec![], live: None });
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("prune_after_stop"));
}

#[test]
fn prune_all_default_refuses() {
    assert_eq!(NoPruning.prune_all(&Prune { versions: vec![], live: None }),
        Err("prune_all: this store cannot prune".into()));
}
