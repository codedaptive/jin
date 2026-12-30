use crate::{WatchConfig, WatchTable};
use serde::de::{
    value::MapAccessDeserializer, Deserialize, Deserializer, Error, MapAccess, Visitor,
};
use std::fmt;

impl<'de> Deserialize<'de> for WatchConfig {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(WatchVisitor)
    }
}

struct WatchVisitor;

impl<'de> Visitor<'de> for WatchVisitor {
    type Value = WatchConfig;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("watch = true, watch = false or a [watch] table")
    }

    fn visit_bool<E: Error>(self, on: bool) -> Result<WatchConfig, E> {
        Ok(WatchConfig::Boolean(on))
    }

    fn visit_map<M: MapAccess<'de>>(self, map: M) -> Result<WatchConfig, M::Error> {
        WatchTable::deserialize(MapAccessDeserializer::new(map)).map(WatchConfig::Table)
    }
}
