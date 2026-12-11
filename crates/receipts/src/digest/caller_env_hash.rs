use super::sha256_hex;

/// What a receipt records for one variable the check names in `caller_env` (spec s7): `None` where the variable is
/// unset, else the first 16 hex digits of the SHA-256 of its value's bytes, never the value. Set and empty is a value:
/// it hashes the empty bytes, which is not `None`.
pub fn caller_env_hash(value: Option<&[u8]>) -> Option<String> {
    value.map(|bytes| sha256_hex(bytes)[..16].to_owned())
}
