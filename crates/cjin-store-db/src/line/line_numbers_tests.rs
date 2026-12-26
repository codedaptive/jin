// codechi:test zut
use super::line_numbers;

#[test]
fn only_the_named_stores_are_in_the_line_in_number_order() {
    let cases: [(&str, &[&str], &[u32]); 11] = [
        ("no files", &[], &[]),
        ("first store", &["proof.db"], &[1]),
        ("order by number, not by text", &["proof.10.db", "proof.2.db", "proof.db"], &[1, 2, 10]),
        ("gaps stay gaps", &["proof.7.db", "proof.3.db"], &[3, 7]),
        ("number one has no numbered name", &["proof.1.db", "proof.0.db"], &[]),
        ("leading zero", &["proof.02.db", "proof.2.db"], &[2]),
        ("not decimal", &["proof.+2.db", "proof.-2.db", "proof.2a.db", "proof.x.db", "proof..db", "proof.2.3.db"], &[]),
        ("store being made", &["proof.new.db", "proof.2.new.db"], &[]),
        ("files beside a store", &["proof.db-wal", "proof.2.db-shm", "proof.open-lock", "proof.2.set-aside-lock"], &[]),
        ("another repository", &["other.db", "other.2.db", "proof2.db", "proofs.2.db", "a.proof.2.db"], &[]),
        ("number out of range", &["proof.99999999999.db", "proof.4.db"], &[4]),
    ];
    let mut failed = Vec::new();
    for (case, files, expected) in cases {
        let actual = line_numbers("proof", files.iter().copied());
        if actual != expected {
            failed.push(format!("{case}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failed.is_empty(), "failed cases:\n{}", failed.join("\n"));
}
