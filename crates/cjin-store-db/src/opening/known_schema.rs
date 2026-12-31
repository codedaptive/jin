use super::fate::Fate;
use super::schema_versions::{BUILD, BUILD_TIME, BUILD_WRITES, CALL_HOLDS, ENV_DIGEST, FIRST_COMMIT, REASON, ROOTS, SERIAL, VERSION};

pub(super) fn known_schema(version: i32) -> Fate {
    match version {
        VERSION => Fate::Kept,
        1..=10 | ENV_DIGEST | BUILD_TIME | BUILD_WRITES | CALL_HOLDS | FIRST_COMMIT | ROOTS | BUILD | REASON | SERIAL => Fate::SetAside,
        _ => Fate::Unknown,
    }
}

#[cfg(test)]
#[path = "known_schema_tests.rs"]
mod tests;
