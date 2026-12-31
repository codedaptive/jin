use cjin_rows::Recorded;

pub fn same_bytes(before: Recorded<'_>, now: &str, others_wrote: bool) -> bool {
    match before {
        Recorded::Hash(hash) => {
            !others_wrote && hash == now && hash != cjin_rows::ABSENT
                && !cjin_rows::never_equal(hash) && !cjin_rows::never_equal(now)
        }
        Recorded::Missing | Recorded::Uncomparable => false,
    }
}

#[cfg(test)]
#[path = "same_bytes_tests.rs"]
mod tests;
