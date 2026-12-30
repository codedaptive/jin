// codechi:test zut
use super::{WatchDecision, WatchReport};
use crate::settle::{run, LossJudge};
use std::time::{Duration, Instant};

#[test]
fn only_loss_judged_against_a_staged_run_withdraws_it() {
    let since = Instant::now();
    let mut unstaged = run(since, "a", "r0");
    unstaged.staged_run = None;
    let runs = [unstaged, run(since + Duration::from_millis(2), "b", "r1")];
    for (ms, withdraw) in [(1, false), (2, false), (3, true)] {
        let reports = [WatchReport::Lost { since, received: since + Duration::from_millis(ms), folder: None }];
        let decision = WatchDecision::judge(&LossJudge, &runs, &reports);
        assert_eq!(decision.withdraw("r1"), withdraw, "loss at {ms} ms");
    }
}
