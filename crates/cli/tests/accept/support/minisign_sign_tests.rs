use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use ed25519_dalek::{Signature, Verifier};

use super::blake2b512;
use super::minisign_key_tests::RFC8032_SEED;
use super::{minisign_sign, MinisignKey};

/// What the real minisign 0.12 wrote (`minisign -S -t "tn accept"`) for "a receipt\n" with RFC8032_SEED and key id
/// 01..08; Ed25519 is deterministic, so the same key, bytes and comment give the same text.
const MINISIGN_WROTE: &str = "untrusted comment: signature from minisign secret key\n\
    RUQBAgMEBQYHCISbB0pviAzd2v5bh/5xSDOgMv4pvY8iEUAb1JBE7uxqJ2sH52HIqKWIu82xhC7bloz75V2fo/0rTbKvEAfitQ0=\n\
    trusted comment: tn accept\n\
    s5wXhESWDeOx5e8uTaKr5O39fphcg+J9yUtXWXT6ND7ZkXSWznQtEPPH/sqsg1ahO7+2iujBNp1yRGcQ+w5XDw==\n";

#[test]
fn minisign_sign_writes_what_minisign_writes_and_it_verifies() {
    let key = MinisignKey::new(RFC8032_SEED, [1, 2, 3, 4, 5, 6, 7, 8]);
    let text = minisign_sign(&key, b"a receipt\n", "tn accept");
    assert_eq!(text, MINISIGN_WROTE);

    let lines: Vec<&str> = text.lines().collect();
    let blob = STANDARD.decode(lines[1]).unwrap_or_default();
    assert_eq!(blob.len(), 74, "\"ED\", the key id and a 64-byte signature");
    assert_eq!(&blob[..10], b"ED\x01\x02\x03\x04\x05\x06\x07\x08");
    let signature = Signature::from_slice(&blob[10..]).expect("a 64-byte signature");
    let verifying = key.signing.verifying_key();
    assert!(verifying.verify(&blake2b512(b"a receipt\n"), &signature).is_ok(), "signs the BLAKE2b-512 prehash");
    assert!(verifying.verify(&blake2b512(b"a receipt"), &signature).is_err(), "and no other bytes");

    let mut signed_comment = blob[10..].to_vec();
    signed_comment.extend_from_slice(b"tn accept");
    let global = Signature::from_slice(&STANDARD.decode(lines[3]).unwrap_or_default()).expect("a 64-byte signature");
    assert!(verifying.verify(&signed_comment, &global).is_ok(), "the global signature covers sig || trusted comment");
}
