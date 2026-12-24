use std::time::SystemTime;

pub(crate) fn kept_since(changed: Option<SystemTime>, started: SystemTime) -> bool {
    let Some(time) = changed else { return true };
    started.checked_sub(cjin_rows::change_margin(time)).is_none_or(|floor| time >= floor)
}

#[cfg(test)]
#[path = "kept_since_tests.rs"]
mod kept_since_tests;
