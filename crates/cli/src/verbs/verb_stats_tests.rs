use super::verb_stats;
use crate::args::StatsArgs;

#[test]
fn stats_window_and_output() {
    let log = concat!(
        "{\"time\":\"1970-01-03T00:00:00Z\",\"top\":null,\"folder\":\"/r\",\"checks\":[]}\n",
        "{\"time\":\"1970-01-05T00:00:00Z\",\"top\":null,\"folder\":\"/r\",\"checks\":[]}\n",
        "{\"time\":\"1970-01-10T23:30:00Z\",\"top\":null,\"folder\":\"/r\",\"checks\":[]}\n",
    );
    let savings = concat!(
        "{\"time\":\"1970-01-03T00:00:00Z\",\"top\":\"/w/alpha\",\"folder\":\"/w/alpha\",\"verb\":\"run\",\"output_tokens\":0,\"baseline_tokens\":1000}\n",
        "{\"time\":\"1970-01-05T00:00:00Z\",\"top\":\"/w/alpha\",\"folder\":\"/w/alpha\",\"verb\":\"run\",\"output_tokens\":10,\"baseline_tokens\":50}\n",
    );
    const ESTIMATE: &str = "  tokens saved is an estimate: characters / 4 of the raw output the answered and run checks would have shown, less ccjin's output\n";
    let both = format!("ccjin run on this machine since 1970-01-04T00:00:00Z: 2 calls, 0 checks run, 0 answered from a receipt (0% answered), 0 s running, 0 s saved, ≈ 40 tokens saved (estimate)\n{ESTIMATE}  alpha: 0 calls, 0 checks run, 0 answered from a receipt (0% answered), 0 s running, 0 s saved, ≈ 40 tokens saved (estimate)\nnext: ccjin run\n");
    let savings_only = format!("ccjin run on this machine since 1970-01-04T00:00:00Z: 0 calls, 0 checks run, 0 answered from a receipt (0% answered), 0 s running, 0 s saved, ≈ 40 tokens saved (estimate)\n{ESTIMATE}  alpha: 0 calls, 0 checks run, 0 answered from a receipt (0% answered), 0 s running, 0 s saved, ≈ 40 tokens saved (estimate)\nnext: ccjin run\n");
    for (args, runs, saved, expected) in [
        (StatsArgs::default(), Some(log), Some(savings), both),
        (StatsArgs::default(), None, Some(savings), savings_only),
        (StatsArgs { since_ms: Some(3_600_000), json: true }, Some(log), Some(savings), "{\"verb\":\"stats\",\"since\":\"1970-01-10T23:00:00Z\",\"record\":true,\"tokens_estimate\":\"characters / 4 of the raw output the answered and run checks would have shown, less this output\",\"calls\":1,\"checks_run\":0,\"checks_answered\":0,\"share_answered\":0,\"answered_unmeasured\":0,\"seconds_running\":0,\"seconds_saved\":0,\"tokens_saved\":0,\"repositories\":[],\"exit\":0,\"next\":\"ccjin run\"}\n".to_owned()),
        (StatsArgs::default(), None, None, "no record of ccjin run on this machine yet: each ccjin run adds one line to runs.jsonl, unless stats = false in ~/.config/ccjin/config.toml\nnext: ccjin run\n".to_owned()),
    ] {
        let answer = verb_stats(&args, runs, saved, 864_000);
        assert_eq!(answer.code, 0);
        assert_eq!(answer.stdout, expected);
        assert_eq!(answer.runs, None);
    }
}
