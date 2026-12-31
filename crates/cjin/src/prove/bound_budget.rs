use super::bound::Bound;
use std::time::Duration;

impl cjin_runner::Budget for Bound {
    fn fits(&self, need: Duration) -> bool {
        let ok = self.ready(need);
        if !ok {
            self.denied.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert(need);
        }
        ok
    }

    fn spend(&self) {}
}
