use serde::Deserialize;

/// The one member of a receipt's text `replaces_of` reads; every other member is skipped.
#[derive(Deserialize)]
struct ReplacesMember {
    #[serde(default)]
    replaces: Vec<String>,
}

/// The ids a receipt's text names in its `replaces` (spec s7): empty when the member is absent or the text does not
/// read as an object holding a list of strings there. Callers pass text `receipt_from_bytes` has already accepted, so
/// a bad member reads as empty only for a text written by hand; that can only leave a pair to dispute, never hide one.
pub(crate) fn replaces_of(bytes: &[u8]) -> Vec<String> {
    serde_json::from_slice::<ReplacesMember>(bytes).map(|member| member.replaces).unwrap_or_default()
}
