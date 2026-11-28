use serde::{Deserialize, Deserializer, Serialize};

/// The `time` part of a receipt's JSON text (`ReceiptMirror`): a time that is not measured is written `null`, never
/// left out. Each time reads as `None` when its key is absent, `Some(None)` when it is `null` and `Some(Some(n))` for
/// a number, so the reader can refuse an absent key where `durations` say the key must be there.
#[derive(Serialize, Deserialize)]
pub(super) struct TimeText {
    pub(super) started_ms: u64,
    #[serde(default, deserialize_with = "present")]
    pub(super) wall_seconds: Option<Option<f64>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) cpu_seconds: Option<Option<f64>>,
    #[serde(default, deserialize_with = "present")]
    pub(super) build_seconds: Option<Option<f64>>,
    pub(super) load: Option<f64>,
}

/// A key that is there, `null` or a number; serde's own `Option<Option<_>>` would read `null` as absent.
fn present<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<f64>>, D::Error> {
    Option::<f64>::deserialize(deserializer).map(Some)
}
