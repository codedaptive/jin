use super::test_signer::TestSigner;
use super::{SignatureError, TrustedKeys};

#[test]
fn from_key_file_reads_one_key_per_line() {
    let (first, second) = (TestSigner::new().key_file_text(), TestSigner::new().key_file_text());
    let third = TestSigner::new().key_file_text();
    let block = |id: &str, key: &str| format!("untrusted comment: minisign public key {id}\n{key}\n");
    let rows = [
        ("a whole minisign .pub file", format!("untrusted comment: minisign public key 1A2B\n{first}\n"), Ok(1)),
        ("two keys, comments and blanks", format!("# approved keys\n\n  {first}  \n# second\n{second}\n\n"), Ok(2)),
        ("two .pub files back to back", block("1A2B", &first) + &block("3C4D", &second), Ok(2)),
        (
            "three .pub files back to back",
            block("1A2B", &first) + &block("3C4D", &second) + &block("5E6F", &third),
            Ok(3),
        ),
        ("empty text", String::new(), Ok(0)),
        ("a bad third line", format!("# keys\n{first}\nnot-base64!\n{second}\n"), Err(3)),
    ];
    for (case, text, expected) in rows {
        let read = TrustedKeys::from_key_file(&text);
        match (read, expected) {
            (Ok(keys), Ok(count)) => assert_eq!(keys.keys.len(), count, "{case}"),
            (Err(SignatureError::KeyFile { line, .. }), Err(bad_line)) => assert_eq!(line, bad_line, "{case}"),
            (read, _) => panic!("{case}: {read:?}"),
        }
    }
}
