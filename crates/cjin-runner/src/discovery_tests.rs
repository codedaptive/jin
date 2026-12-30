// codechi:test zut
use crate::Discovery;

#[test]
fn default_discovery_has_empty_evidence() {
    let evidence = Discovery::default().evidence;

    assert!(evidence.created.is_empty(), "created");
    assert!(evidence.removed.is_empty(), "removed");
    assert!(evidence.renamed.is_empty(), "renamed");
    assert!(evidence.unresolved.is_empty(), "unresolved");
}
