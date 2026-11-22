use minisign::KeyPair;

pub(crate) struct TestSigner {
    keys: KeyPair,
}

impl TestSigner {
    pub(crate) fn new() -> Self {
        Self { keys: KeyPair::generate_unencrypted_keypair().unwrap() }
    }

    pub(crate) fn key_file_text(&self) -> String {
        self.keys.pk.to_base64()
    }

    pub(crate) fn sign(&self, receipt: &[u8]) -> Vec<u8> {
        minisign::sign(Some(&self.keys.pk), &self.keys.sk, receipt, Some("test"), None)
            .unwrap()
            .into_string()
            .into_bytes()
    }
}
