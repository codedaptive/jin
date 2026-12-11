use super::stats_plain;
use crate::savings::{Stats, StatsTotals};

pub(super) fn sample() -> Stats {
    Stats {
        recorded: true,
        total: StatsTotals { calls: 3, checks_run: 2, checks_answered: 1, share_answered: 33, answered_unmeasured: 1, seconds_running: 12, seconds_saved: 4, tokens_saved: 900 },
        repositories: vec![
            ("alpha".into(), StatsTotals { calls: 2, checks_run: 1, checks_answered: 1, share_answered: 50, answered_unmeasured: 1, seconds_running: 5, seconds_saved: 4, tokens_saved: 700 }),
            ("beta".into(), StatsTotals { calls: 1, checks_run: 1, seconds_running: 7, ..Default::default() }),
        ],
    }
}

#[test]
fn renders_stats_plain() {
    let mut measured = sample();
    measured.total.answered_unmeasured = 0;
    let cases = [
        (sample(), concat!("ccjin run on this machine since 1970-01-01T00:00:00Z: 3 calls, 2 checks run, 1 answered from a receipt (33% answered), 12 s running, 4 s saved, ≈ 900 tokens saved (estimate)\n", "  tokens saved is an estimate: characters / 4 of the raw output the answered and run checks would have shown, less ccjin's output\n", "  1 answered with no measured wall: counted, not timed\n", "  alpha: 2 calls, 1 checks run, 1 answered from a receipt (50% answered), 5 s running, 4 s saved, ≈ 700 tokens saved (estimate)\n", "  beta: 1 calls, 1 checks run, 0 answered from a receipt (0% answered), 7 s running, 0 s saved, ≈ 0 tokens saved (estimate)\n", "next: ccjin run\n")),
        (measured, concat!("ccjin run on this machine since 1970-01-01T00:00:00Z: 3 calls, 2 checks run, 1 answered from a receipt (33% answered), 12 s running, 4 s saved, ≈ 900 tokens saved (estimate)\n", "  tokens saved is an estimate: characters / 4 of the raw output the answered and run checks would have shown, less ccjin's output\n", "  alpha: 2 calls, 1 checks run, 1 answered from a receipt (50% answered), 5 s running, 4 s saved, ≈ 700 tokens saved (estimate)\n", "  beta: 1 calls, 1 checks run, 0 answered from a receipt (0% answered), 7 s running, 0 s saved, ≈ 0 tokens saved (estimate)\n", "next: ccjin run\n")),
        (Stats::default(), "no record of ccjin run on this machine yet: each ccjin run adds one line to runs.jsonl, unless stats = false in ~/.config/ccjin/config.toml\nnext: ccjin run\n"),
    ];
    for (stats, expected) in cases {
        assert_eq!(stats_plain(&stats, "1970-01-01T00:00:00Z"), expected);
    }
}
