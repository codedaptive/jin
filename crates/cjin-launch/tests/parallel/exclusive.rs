// codechi:test rit
use super::*;

#[test]
fn nested_builds_run_alone_between_two_parallel_groups() {
    let mut launch = Launch::default();
    launch.exclusive = ["p:2".into(), "p:3".into()].into();
    let pair = Barrier::new(2);
    let completed = AtomicUsize::new(0);
    let mut report = Report::default();
    launch.files = files_of(&cases());
    launch.run(&Memory::default(), "host", &cases(), &mut report, 4, |_| Ready::Yes, |_| (".".to_string(), None), |unit| {
        let case = unit[0];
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
        response(case).map(|run| vec![run])
    }).unwrap();
    assert_eq!(completed.load(SeqCst), 6);
    let mut ran: Vec<&str> = report.ran.iter().map(|r| r.case.id.as_str()).collect();
    ran.sort();
    assert_eq!(ran, ["p:0", "p:1", "p:2", "p:3", "p:4", "p:5"]);
}

#[test]
fn a_partial_parallel_group_cannot_start_the_following_exclusive_test() {
    let mut launch = Launch::default();
    launch.exclusive.insert("p:2".into());
    let granted = std::sync::atomic::AtomicBool::new(false);
    let launched = std::sync::Mutex::new(Vec::new());
    let mut report = Report::default();
    let ready = |_| if granted.swap(true, SeqCst) { Ready::No } else { Ready::Yes };
    launch.files = files_of(&cases());
    let result = launch.run(&Memory::default(), "host", &cases(), &mut report, 2, ready, |_| (".".to_string(), None), |unit| {
        launched.lock().unwrap().push(unit[0].id.clone());
        response(unit[0]).map(|run| vec![run])
    });
    assert!(matches!(result, Err(RunFault::Stopped(StopKind::PassedOver, _))));
    assert_eq!(launched.into_inner().unwrap(), ["p:0"]);
    assert_eq!(report.ran.len(), 1);
    assert_eq!(report.remaining, 5);
}

#[test]
fn an_untraceable_child_keeps_its_reason_and_later_tests_run() {
    for jobs in [1, 3] {
        let db = Memory::default();
        let mut report = Report::default();
        let message = "xcodebuild (NotInjected)";
        Launch { files: files_of(&cases()), ..Launch::default() }.run(&db, "host", &cases(), &mut report, jobs, |_| Ready::Yes, |_| (".".to_string(), None), |unit| {
            let case = unit[0];
            if case.id == "p:2" {
                return Err(RunError::from(Ending::Pending {
                    message: message.into(), fault: Some(message.into()), changed: None, tracer_fault: false,
                    retry_on_change: Some(vec![Row::new(WT, "input", "unchanged")]),
                    reads: Vec::new(),
                }));
            }
            response(case).map(|run| vec![run])
        }).unwrap();
        assert_eq!(report.ran.len(), 5);
        assert!(report.ran.iter().any(|r| r.case.id == "p:5"));
        assert_eq!(report.remaining, 1);
        assert_eq!(report.pending[0].1, [message]);
        let two = ["p:2".to_string()];
        assert_eq!(db.pending_of(&two).unwrap()["p:2"].0, message);
        assert!(!db.registrations_of(&two).unwrap().by_test.contains_key("p:2"));
    }
}
