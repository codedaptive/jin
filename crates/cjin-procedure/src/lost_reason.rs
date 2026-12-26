use cjin_store::{Registrations, UNREADABLE_KEY};

pub fn lost_reason<'a>(regs: &'a Registrations, test: &str, key: &str) -> Option<&'a str> {
    regs.unreadable_inputs.get(test).filter(|keys| keys.contains(key))?;
    regs.missing.get(test)?.get(key).map(String::as_str).filter(|reason| *reason != UNREADABLE_KEY)
}

#[cfg(test)]
#[path = "lost_reason_tests.rs"]
mod tests;
