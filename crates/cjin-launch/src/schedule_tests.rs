// codechi:test zut
use super::schedule;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::TestRun;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Mutex;
use std::time::Duration;

#[test]
fn schedule_passes_over_units_that_do_not_fit() {
    let left = Duration::from_secs(10);
    for (seconds, jobs, exclusive_first, expected) in [
        (vec![100, 1], 1, false, vec![1]),
        (vec![1, 100, 1], 1, false, vec![0, 2]),
        (vec![100, 200], 1, false, vec![]),
        (vec![100, 1], 2, true, vec![1]),
        (vec![100, 1, 1], 2, false, vec![1, 2]),
    ] {
        let cases: Vec<_> = (0..seconds.len()).map(|index| {
            let node = index.to_string();
            TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }
        }).collect();
        let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
        let needs: BTreeMap<_, _> = cases.iter().enumerate()
            .map(|(i, case)| (&case.id, (i, Duration::from_secs(seconds[i])))).collect();
        let mut exclusive = BTreeSet::new();
        if exclusive_first {
            exclusive.insert(cases[0].id.clone());
        }
        let launched = Mutex::new(Vec::new());
        let mut published = Vec::new();
        let started = schedule(
            &units, jobs, &exclusive,
            |unit| needs[&unit[0].id].1,
            |need| need <= left,
            |unit| {
                launched.lock().unwrap().push(needs[&unit[0].id].0);
                Ok(vec![TestRun {
                    reason: None,
                    input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
                    leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
                    untracked: Vec::new(),
                }])
            },
            |_, _| {}, 0,
            |index, _| {
                published.push(index);
                true
            },
        );
        let mut launched = launched.into_inner().unwrap();
        if jobs > 1 {
            launched.sort_unstable();
            published.sort_unstable();
        }
        assert_eq!(published, expected, "published for {seconds:?}, jobs={jobs}");
        assert_eq!(launched, expected, "launched for {seconds:?}, jobs={jobs}");
        assert_eq!(started, expected.len(), "started for {seconds:?}, jobs={jobs}");
    }
}
