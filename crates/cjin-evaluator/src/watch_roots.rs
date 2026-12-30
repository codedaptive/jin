use crate::Evaluator;
use cjin_rows::WatchRoots;
use std::path::PathBuf;

impl WatchRoots for Evaluator {
    fn watch_roots(&self, listing_roots: &[String], keep_going: &dyn Fn() -> bool) -> Vec<PathBuf> {
        let top = plain_path::plain(&self.top);
        let mut pairs = vec![(top.clone(), self.real_top.as_ref().unwrap_or(&top).clone())];
        let outside = self.outside_roots.lock().unwrap_or_else(|e| e.into_inner()).clone();
        for pair in outside.iter() {
            if !keep_going() {
                return Vec::new();
            }
            pairs.push(pair.clone());
        }
        for root in listing_roots {
            if !keep_going() {
                return Vec::new();
            }
            self.walk_listing(root, keep_going, |_, _| {}, Some(&mut pairs));
        }
        self.watch_aliases.publish(pairs, keep_going)
    }

    fn listing_links(&self, root: &str, keep_going: &dyn Fn() -> bool) -> Vec<(PathBuf, PathBuf)> {
        let mut links = Vec::new();
        self.walk_listing(root, keep_going, |_, _| {}, Some(&mut links));
        links
    }
}
