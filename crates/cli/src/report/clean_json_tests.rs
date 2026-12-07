use super::clean_json;
use receipts::{SweepFailure, Swept};

/// One case: the removed paths, the failures as (path, why), the age, the exit code, the next step and the answer.
type Row<'a> = (&'a [&'a str], &'a [(&'a str, &'a str)], u64, u8, &'a str, &'a str);

#[test]
fn wo_cli_77b_clean_json() {
    let rows: &[Row] = &[
        (
            &[".jin/logs/0123456789abcdef.log", ".jin/moved-results/1700000000000/results.xml"],
            &[],
            2_592_000_000,
            0,
            "ccjin run",
            "{\"verb\":\"clean\",\"older_than_ms\":2592000000,\"logs\":[\".jin/logs/0123456789abcdef.log\"],\
             \"moved_results\":[\".jin/moved-results/1700000000000/results.xml\"],\"exit\":0,\"next\":\"ccjin run\"}\n",
        ),
        (
            &[],
            &[],
            45_000,
            0,
            "ccjin run",
            "{\"verb\":\"clean\",\"older_than_ms\":45000,\"logs\":[],\"moved_results\":[],\"exit\":0,\
             \"next\":\"ccjin run\"}\n",
        ),
        (
            &[".jin/logs/0123456789abcdef.log"],
            &[(".jin/moved-results/1/results.xml", "Permission denied (os error 13)")],
            2_592_000_000,
            5,
            "1 path in the store could not be removed or listed; run ccjin clean again",
            "{\"verb\":\"clean\",\"older_than_ms\":2592000000,\"logs\":[\".jin/logs/0123456789abcdef.log\"],\
             \"moved_results\":[],\"failed\":[{\"path\":\".jin/moved-results/1/results.xml\",\
             \"why\":\"Permission denied (os error 13)\"}],\"exit\":5,\
             \"next\":\"1 path in the store could not be removed or listed; run ccjin clean again\"}\n",
        ),
    ];
    for (removed, failed, age, code, next, expected) in rows {
        let swept = Swept {
            removed: removed.iter().map(|p| (*p).to_owned()).collect(),
            failed: failed.iter().map(|(path, why)| SweepFailure { path: (*path).to_owned(), why: (*why).to_owned() }).collect(),
        };
        assert_eq!(clean_json(&swept, *age, *code, next), *expected, "{swept:?} {age}");
    }
}
