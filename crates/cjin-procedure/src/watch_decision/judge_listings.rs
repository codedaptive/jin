use super::WatchDecision;
use cjin_discovery::StagedListing;
use cjin_rows::{WatchJudge, WatchJudgment, WatchReport};

impl WatchDecision {
    pub fn judge_listings(&mut self, watcher: &dyn WatchJudge, listings: &[StagedListing], reports: &[WatchReport]) {
        for listing in listings {
            if let Some(link) = &listing.unwatched_link {
                self.listings.insert(listing.id.clone(), link.clone());
                continue;
            }
            match watcher.judge(listing.started, &listing.reads, &listing.evidence, reports) {
                WatchJudgment::Kept => {}
                WatchJudgment::Lost => {
                    self.lost_listings.insert(listing.id.clone());
                }
                WatchJudgment::Changed(path) => {
                    self.listings.insert(listing.id.clone(), path.display().to_string());
                }
            }
        }
    }
}
