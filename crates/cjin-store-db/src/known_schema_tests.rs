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
        (11, Fate::Kept),
        (13, Fate::Kept),
        (14, Fate::Kept),
        (15, Fate::Kept),
        (16, Fate::Kept),
        (17, Fate::Kept),
        (19, Fate::Kept),
        (0, Fate::Unknown),
        (12, Fate::Unknown),
        (18, Fate::Unknown),
        (20, Fate::Unknown),
    ] {
        let actual = known_schema(version);
        if actual != expected {
            failed.push(format!("schema {version}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}
