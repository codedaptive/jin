use super::*;

#[test]
fn nested_builds_run_alone_between_two_parallel_groups() {
    let mut batch = Batch::default();
    batch.exclusive = ["p:2".into(), "p:3".into()].into();
    let pair = Barrier::new(2);
    let completed = AtomicUsize::new(0);
    let mut report = Report::default();
    batch.run(&Memory::default(), "host", &cases(), &mut report, 4, || true, |case| {
        match case.id.as_str() {
            "p:2" => assert_eq!(completed.load(SeqCst), 2),
            "p:3" => assert_eq!(completed.load(SeqCst), 3),
            _ => {
                if case.id.as_str() > "p:3" {
                    assert!(completed.load(SeqCst) >= 4);
                }
                pair.wait();
            }
        }
        completed.fetch_add(1, SeqCst);
        response(case)
    }).unwrap();
    assert_eq!(completed.load(SeqCst), 6);
    assert_eq!(report.ran.iter().map(|r| r.case.id.as_str()).collect::<Vec<_>>(), ["p:0", "p:1", "p:3", "p:4", "p:5"]);
}

#[test]
fn a_partial_parallel_group_cannot_start_the_following_exclusive_test() {
    let mut batch = Batch::default();
    batch.exclusive.insert("p:2".into());
    let mut permits = [true, false, true].into_iter();
    let mut report = Report::default();
    batch.run(&Memory::default(), "host", &cases(), &mut report, 2,
        || permits.next().unwrap_or(false), response).unwrap();
    assert_eq!(report.ran.len(), 1);
    assert_eq!(report.remaining, 5);
    assert_eq!(permits.next(), Some(true));
}
