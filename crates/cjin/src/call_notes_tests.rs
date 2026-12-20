// codechi:test zut
use super::call_notes::call_notes;
use cjin_runner::{Met, UnseenProgram};
use procio::UnseenWhy::{self, *};

fn unseen(program: &str, why: UnseenWhy, met: Met) -> UnseenProgram {
    UnseenProgram::new(&procio::Unseen { program: program.into(), why }, met)
}

#[test]
fn call_notes_says_each_line_once_per_program_and_reason() {
    let building = || Met::Building { workspace: "/repo".into() };
    let listing = || Met::Listing { root: "py".into() };
    let running = || Met::Running { test: "t1".into() };
    let rows = vec![
        ("building and listing", vec![], vec![unseen("/usr/local/bin/tool", NotInjected, building()), unseen("/usr/local/bin/tool", NotInjected, listing())],
         vec!["the tracer could not see /usr/local/bin/tool (did not announce its start) while building /repo, while listing py."]),
        ("two reasons", vec![], vec![unseen("child", ReadLost, running()), unseen("child", NotInjected, running())],
         vec!["the tracer could not see child (reads lost) while running t1.", "the tracer could not see child (did not announce its start) while running t1."]),
        ("two programs", vec![], vec![unseen("a", ReadLost, building()), unseen("b", ReadLost, building())],
         vec!["the tracer could not see a (reads lost) while building /repo.", "the tracer could not see b (reads lost) while building /repo."]),
        ("place said once", vec![], vec![unseen("a", ReadLost, building()), unseen("a", ReadLost, building())],
         vec!["the tracer could not see a (reads lost) while building /repo."]),
        ("each reason worded", vec![], vec![unseen("b", TracerCannotStart, running()), unseen("c", Compat32, running())],
         vec!["the tracer could not see b (the tracer could not start) while running t1.", "the tracer could not see c (a 32-bit program) while running t1."]),
        ("protected last", vec![vec!["pytest"]], vec![unseen("/usr/bin/true", Protected, running()), unseen("/bin/cp", Protected, building()), unseen("/usr/bin/codesign", TraceForbidden, running()), unseen("/usr/bin/true", Protected, running()), unseen("x", ReadLost, listing())],
         vec!["pytest", "the tracer could not see x (reads lost) while listing py.", "Programs the system protects from tracing ran untraced, as they are normally run: /bin/cp, /usr/bin/codesign, /usr/bin/true. What they read while the tests ran was not observed; each test covers what it is built from."]),
        ("copy failed", vec![], vec![unseen("/usr/bin/xcrun", CopyFailed("code signature has entitlements".into()), running()), unseen("/usr/bin/xcrun", CopyFailed("code signature has entitlements".into()), building()), unseen("/usr/bin/xcrun", CopyFailed("permission denied".into()), running())],
         vec!["the tracer could not see /usr/bin/xcrun (its traced copy failed: code signature has entitlements) while running t1, while building /repo.", "the tracer could not see /usr/bin/xcrun (its traced copy failed: permission denied) while running t1."]),
        ("pytest last", vec![vec!["cargo"], vec!["swift"], vec!["pytest"]], vec![], vec!["cargo", "swift", "pytest"]),
        ("shared cause", vec![vec!["shared"], vec!["swift"], vec!["shared"]], vec![], vec!["shared", "swift"]),
        ("none", vec![], vec![], vec![]),
        ("note equal to a line", vec![vec!["the tracer could not see x (reads lost) while listing py.", "after"]], vec![unseen("x", ReadLost, listing())],
         vec!["the tracer could not see x (reads lost) while listing py.", "after"]),
    ];
    for (name, notes, unseen, expected) in rows {
        let notes: Vec<Vec<String>> = notes.into_iter().map(|group| group.into_iter().map(String::from).collect()).collect();
        assert_eq!(call_notes(notes, unseen), expected, "{name}");
    }
}
