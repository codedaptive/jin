use super::reason_order::reason_order;
use super::unmet::Unmet;
use super::Database;

impl Database {
    pub(super) fn meet(&self, found: Vec<Unmet>) {
        let mut met = self.7.lock().unwrap_or_else(|e| e.into_inner());
        for mut unmet in found {
            match met.iter_mut().find(|held| held.key == unmet.key) {
                Some(held) => {
                    held.unread.reason = reason_order(&format!("{}; {}", held.unread.reason, unmet.unread.reason));
                }
                None => {
                    unmet.unread.reason = reason_order(&unmet.unread.reason);
                    met.push(unmet);
                }
            }
        }
    }
}
