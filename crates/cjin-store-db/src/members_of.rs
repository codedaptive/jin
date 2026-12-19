use cjin_rows::program_hash;

pub(super) fn members_of(digest: &str, data: &str) -> Option<Vec<usize>> {
    if program_hash(data.as_bytes()) != digest {
        return None;
    }
    serde_json::from_str(data).ok()
}

#[cfg(test)]
#[path = "members_of_tests.rs"]
mod tests;
