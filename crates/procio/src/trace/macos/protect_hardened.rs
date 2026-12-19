use crate::{Unseen, UnseenWhy};
use std::path::Path;

pub(crate) fn protect_hardened(unseen: Vec<Unseen>, protects: impl Fn(&Path) -> bool) -> Vec<Unseen> {
    let mut result = Vec::with_capacity(unseen.len());
    for mut entry in unseen {
        if entry.why == UnseenWhy::NotInjected && protects(&entry.program) {
            entry.why = UnseenWhy::Protected;
        }
        if !result.contains(&entry) {
            result.push(entry);
        }
    }
    result
}
