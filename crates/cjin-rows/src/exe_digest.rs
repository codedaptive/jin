use sha2::{Digest, Sha256};
use std::io::{self, Read};

pub(crate) fn exe_digest(mut reader: impl Read) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 1 << 16];
    loop {
        let read = match reader.read(&mut buffer) {
            Ok(0) => break,
            Ok(read) => read,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        hasher.update(&buffer[..read]);
    }
    Ok(format!("exe-{}", hasher.finalize().iter().take(12).map(|b| format!("{b:02x}")).collect::<String>()))
}

#[cfg(test)]
#[path = "exe_digest_tests.rs"]
mod tests;
