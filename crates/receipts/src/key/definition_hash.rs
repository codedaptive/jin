/// The check definition's hash as the caller has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DefinitionHash<'a> {
    /// The raw digest bytes; the key hex-encodes them.
    Bytes(&'a [u8]),
    /// A hex string; the key checks it and lowercases it.
    Hex(&'a str),
}
