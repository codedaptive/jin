use super::TestBuilds;

impl Drop for TestBuilds {
    fn drop(&mut self) {
        let pending: Vec<_> = self.slots.lock().unwrap_or_else(|e| e.into_inner())
            .iter_mut()
            .filter_map(|(root, slot)| slot.pending.take().map(|record| (root.clone(), record)))
            .collect();
        for (root, record) in pending {
            if !cjin_runner::may_place_cache() {
                return;
            }
            self.place(&root, &record);
        }
    }
}
