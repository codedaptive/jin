use sha2::{Digest, Sha256};

pub(super) fn feedback_id(kind: &str, joined: &str) -> String {
    let digest = Sha256::digest(format!("{kind}\n{joined}").as_bytes());
    digest.iter().take(12).map(|b| format!("{b:02x}")).collect()
}
