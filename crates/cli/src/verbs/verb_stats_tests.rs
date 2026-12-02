use super::verb_stats;
use crate::args::StatsArgs;

#[test]
fn stats_window_and_output() {
    let log = concat!(
        "{\"time\":\"1970-01-03T00:00:00Z\",\"top\":null,\"folder\":\"/r\",\"checks\":[]}\n",
        "{\"time\":\"1970-01-05T00:00:00Z\",\"top\":null,\"folder\":\"/r\",\"checks\":[]}\n",
        "{\"time\":\"1970-01-10T23:30:00Z\",\"top\":null,\"folder\":\"/r\",\"checks\":[]}\n",
    );
    for (args, input, expected) in [
        (StatsArgs::default(), Some(log), "ccjin run on this machine since 1970-01-04T00:00:00Z: 2 calls, 0 checks run, 0 answered from a receipt (0% answered), 0 s running, 0 s saved\nnext: ccjin run\n"),
        (StatsArgs { since_ms: Some(3_600_000), json: true }, Some(log), "{\"verb\":\"stats\",\"since\":\"1970-01-10T23:00:00Z\",\"record\":true,\"calls\":1,\"checks_run\":0,\"checks_answered\":0,\"share_answered\":0,\"answered_unmeasured\":0,\"seconds_running\":0,\"seconds_saved\":0,\"repositories\":[],\"exit\":0,\"next\":\"ccjin run\"}\n"),
        (StatsArgs::default(), None, "no record of ccjin run on this machine yet: each ccjin run adds one line to runs.jsonl, unless stats = false in ~/.config/ccjin/config.toml\nnext: ccjin run\n"),
    ] {
        let answer = verb_stats(&args, input, 864_000);
        assert_eq!(answer.code, 0);
        assert_eq!(answer.stdout, expected);
        assert_eq!(answer.runs, None);
    }
}
