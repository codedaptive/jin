use std::io::{self, ErrorKind, Read};

use sha1::{Digest, Sha1};

use crate::digest::hex_encode;

/// The SHA-1 git blob id of the `len` bytes `reader` gives: the hash of `blob <decimal len>\0` and those bytes, as
/// lowercase hex. The bytes are streamed through the hasher, never held whole. A reader that ends before `len` bytes,
/// or still has bytes after them, is `InvalidData`: the id would not be the file's.
pub fn blob_id_from_reader(reader: &mut impl Read, len: u64) -> io::Result<String> {
    let mut hasher = Sha1::new();
    hasher.update(format!("blob {len}\0").as_bytes());
    if io::copy(&mut reader.by_ref().take(len), &mut hasher)? != len {
        return Err(io::Error::new(ErrorKind::InvalidData, format!("the reader gave fewer than {len} bytes")));
    }
    ends_here(reader, len)?;
    Ok(hex_encode(&hasher.finalize()))
}

/// Ok when `reader` has no byte left; a byte past `len` is `InvalidData`.
fn ends_here(reader: &mut impl Read, len: u64) -> io::Result<()> {
    let mut probe = [0u8; 1];
    loop {
        match reader.read(&mut probe) {
            Ok(0) => return Ok(()),
            Ok(_) => {
                return Err(io::Error::new(ErrorKind::InvalidData, format!("the reader gave more than {len} bytes")))
            }
            Err(error) if error.kind() == ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
}
