use serde::{Deserialize, Deserializer};

/// A key that is there, `null` or a value: `Some(None)` for `null`, `Some(Some(v))` for a value, and with
/// `#[serde(default)]` `None` when the key is absent. Serde's own `Option<Option<_>>` reads `null` as absent.
pub(super) fn present<'de, D: Deserializer<'de>, T: Deserialize<'de>>(d: D) -> Result<Option<Option<T>>, D::Error> {
    Option::<T>::deserialize(d).map(Some)
}
