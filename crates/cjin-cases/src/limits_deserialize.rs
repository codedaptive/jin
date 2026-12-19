use crate::{duration, Limits};
use serde::de::{Deserialize, Deserializer, Error, MapAccess, Visitor};
use std::fmt;

impl<'de> Deserialize<'de> for Limits {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(LimitsVisitor)
    }
}

struct LimitsVisitor;

impl<'de> Visitor<'de> for LimitsVisitor {
    type Value = Limits;

    fn expecting(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a table of build and test limits")
    }

    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Limits, M::Error> {
        let mut limits = Limits::default();
        while let Some(key) = map.next_key::<String>()? {
            let limit = match key.as_str() {
                "test" => &mut limits.test,
                "build" => &mut limits.build,
                _ => return Err(M::Error::custom(format!(
                    "[limits] {key}: not a limit; [limits] holds build and test."
                ))),
            };
            let text = map.next_value::<String>().map_err(|_| {
                M::Error::custom(format!("[limits] {key}: takes a time in quotes, such as \"5m\"."))
            })?;
            *limit = duration(&text).ok_or_else(|| M::Error::custom(format!(
                "[limits] {key}: takes a time above zero such as 150s, 10m or 1h30m, not {text}."
            )))?;
        }
        Ok(limits)
    }
}
