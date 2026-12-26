// codechi:test rit
use super::governor_doc_test_id;

#[test]
fn the_governor_doc_test_id_uses_the_platform_separator_after_src_only() {
    let rows = [
        ('/', "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)"),
        ('\\', "rs:a/doc/lib::src\\governor.rs - governor::Governor (line 13)"),
    ];
    let (_, expected) = rows.iter().find(|(separator, _)| *separator == std::path::MAIN_SEPARATOR).unwrap();
    assert_eq!(governor_doc_test_id(), *expected);
}
