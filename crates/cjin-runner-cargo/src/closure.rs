use super::compilation::{product, Compilation};
use serde_json::Value;
use std::collections::BTreeSet;

pub(super) fn closure(message: &Value, units: &[Compilation], links: Option<&BTreeSet<String>>) -> Vec<usize> {
    let own = &message["package_id"];
    units.iter().enumerate()
        .filter(|(_, u)| {
            let program = u.message["executable"].is_string();
            let package = &u.message["package_id"];
            u.message == *message
                || (package == own && (!program || product(&u.message).is_some_and(|(kind, _)| kind == "bin")))
                || (!program && package.as_str().is_some_and(|id| links.is_some_and(|l| l.contains(id))))
        })
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
#[path = "closure_tests.rs"]
mod tests;
