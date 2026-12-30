// codechi:test zut
use super::{known_schema, Fate};

#[test]
fn every_schema_number_has_one_fate() {
    let mut failed = Vec::new();
    for (version, expected) in [
        (1, Fate::SetAside),
        (2, Fate::SetAside),
        (3, Fate::SetAside),
        (4, Fate::SetAside),
        (5, Fate::SetAside),
        (6, Fate::SetAside),
        (7, Fate::SetAside),
        (8, Fate::SetAside),
        (9, Fate::SetAside),
        (10, Fate::SetAside),
        (11, Fate::SetAside),
        (13, Fate::SetAside),
        (14, Fate::SetAside),
        (15, Fate::SetAside),
        (16, Fate::SetAside),
        (17, Fate::SetAside),
        (19, Fate::SetAside),
        (0, Fate::Unknown),
        (12, Fate::Unknown),
        (18, Fate::Unknown),
        (20, Fate::SetAside),
        (21, Fate::SetAside),
        (22, Fate::Kept),
        (23, Fate::Unknown),
        (100, Fate::Unknown),
    ] {
        let actual = known_schema(version);
        if actual != expected {
            failed.push(format!("schema {version}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}
