use super::{stats_json, stats_plain_tests::sample};
use crate::savings::Stats;

#[test]
fn renders_stats_json() {
    let cases = [
        (sample(), concat!("{\"verb\":\"stats\",\"since\":\"1970-01-01T00:00:00Z\",\"record\":true,\"tokens_estimate\":\"characters / 4 of the raw output the answered and run checks would have shown, less this output\",\"calls\":3,\"checks_run\":2,\"checks_answered\":1,\"share_answered\":33,\"answered_unmeasured\":1,\"seconds_running\":12,\"seconds_saved\":4,\"tokens_saved\":900,\"repositories\":[", "{\"name\":\"alpha\",\"calls\":2,\"checks_run\":1,\"checks_answered\":1,\"share_answered\":50,\"answered_unmeasured\":1,\"seconds_running\":5,\"seconds_saved\":4,\"tokens_saved\":700},", "{\"name\":\"beta\",\"calls\":1,\"checks_run\":1,\"checks_answered\":0,\"share_answered\":0,\"answered_unmeasured\":0,\"seconds_running\":7,\"seconds_saved\":0,\"tokens_saved\":0}],\"exit\":0,\"next\":\"ccjin run\"}\n")),
        (Stats::default(), "{\"verb\":\"stats\",\"since\":\"1970-01-01T00:00:00Z\",\"record\":false,\"tokens_estimate\":\"characters / 4 of the raw output the answered and run checks would have shown, less this output\",\"calls\":0,\"checks_run\":0,\"checks_answered\":0,\"share_answered\":0,\"answered_unmeasured\":0,\"seconds_running\":0,\"seconds_saved\":0,\"tokens_saved\":0,\"repositories\":[],\"exit\":0,\"next\":\"ccjin run\"}\n"),
    ];
    for (stats, expected) in cases {
        assert_eq!(stats_json(&stats, "1970-01-01T00:00:00Z", 0, "ccjin run"), expected);
    }
}
