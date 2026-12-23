// codechi:test zut
use super::missed::missed;

#[test]
fn missed_names_the_record_test_and_reason() {
    assert_eq!(missed("r1", "p:t", "bad bytes"), "the record r1 of p:t is missing: bad bytes.\n");
}
