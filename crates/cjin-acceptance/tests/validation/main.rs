// codechi:test validation
#[path = "../acceptance/fixture.rs"]
#[allow(dead_code)]
mod fixture;
#[path = "../acceptance/scratch_ting.rs"]
#[allow(dead_code)]
mod scratch_ting;
#[path = "../acceptance/project.rs"]
#[allow(dead_code)]
mod project;
#[path = "../acceptance/report.rs"]
#[allow(dead_code)]
mod report;

use fixture::Repo;
use project::Language::{Python, Rust};

#[test]
fn external_edit_full_call_reruns_every_test() {
    use std::{thread, time::Duration};
    let repo = Python.repo();
    let scratch = tempfile::tempdir().unwrap();
    let marker = scratch.path().join("reading");
    repo.write("input", "before");
    Python.add(&repo, "a", "", "pass");
    Python.add(&repo, "reader", "", &format!(r#"import time
    if open("input").read() == "before":
        open({marker:?}, "x").close()
        for _ in range(500):
            if open("input").read() == "after": break
            time.sleep(.01)
        else: assert False"#));
    Python.add(&repo, "z", "", "pass");
    repo.commit();
    let first = thread::scope(|scope| {
        let running = scope.spawn(|| repo.full(5));
        for _ in 0..1000 {
            if marker.is_file() || running.is_finished() { break; }
            thread::sleep(Duration::from_millis(10));
        }
        repo.write("input", "after");
        running.join().unwrap()
    });
    assert!(marker.is_file(), "{first}");
    let reader = Python.id("reader");
    report::left_to_run(&first, "input", &reader);
    assert_eq!(first["ran"], 2, "{first}");
    assert_eq!(first["remaining"], 1);
    let next = repo.full(0);
    report::counts(&next, 3);
    assert_eq!(next["answered"], 0, "{next}");
    assert_eq!(report::test(&next, &reader)["outcome"], "pass", "{next}");
    for name in ["a", "z"] {
        let id = Python.id(name);
        assert_eq!(report::test(&first, &id)["outcome"], "pass");
        assert_ne!(report::test(&next, &id)["result_id"], report::test(&first, &id)["result_id"]);
    }
    repo.write("input", "fixed");
    report::counts(&repo.full(0), 3);
    repo.prove(&[]);
}
