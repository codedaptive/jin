use super::{fate::Fate, BUILD, BUILD_TIME, BUILD_WRITES, CALL_HOLDS, ENV_DIGEST, FIRST_COMMIT, ROOTS};

const SET_ASIDE: [i32; 10] = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10];

pub(super) fn known_schema(version: i32) -> Fate {
    match version {
        ENV_DIGEST | BUILD_TIME | BUILD_WRITES | CALL_HOLDS | FIRST_COMMIT | ROOTS | BUILD => Fate::Kept,
        _ if SET_ASIDE.contains(&version) => Fate::SetAside,
        _ => Fate::Unknown,
    }
}

#[cfg(test)]
#[path = "known_schema_tests.rs"]
mod tests;
