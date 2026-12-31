use crate::{program_hash, UNSET};

pub fn env_digest(value: Option<&[u8]>) -> String {
    value.map_or_else(|| UNSET.to_string(), program_hash)
}
