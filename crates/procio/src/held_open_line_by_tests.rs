// codechi:test zut
use crate::{held_open_line_by, Holder};

#[test]
fn held_open_line_by_names_programs_and_holders_once() {
    let holder = |pid, program: &str| Holder { pid, program: program.into() };
    let cases = [
        (vec![], vec![], None),
        (vec!["sh", "cargo", "sh"], vec![], Some("cargo, sh each exited with its output held open by a process it left; what came later was not read")),
        (vec!["sh"], vec![holder(4242, "sleep")], Some("sh exited with its output held open by a process it left (sleep, pid 4242); what came later was not read")),
        (vec!["sh"], vec![holder(41, "sh"), holder(42, "sleep")], Some("sh exited with its output held open by processes it left (sh, pid 41; sleep, pid 42); what came later was not read")),
        (vec!["sh"], vec![holder(42, "sleep"), holder(41, "sh"), holder(42, "other")], Some("sh exited with its output held open by processes it left (sh, pid 41; sleep, pid 42); what came later was not read")),
        (vec!["sh", "cargo"], vec![holder(42, "sleep")], Some("cargo, sh each exited with its output held open by a process it left (sleep, pid 42); what came later was not read")),
    ];
    for (programs, holders, expected) in cases {
        assert_eq!(held_open_line_by(programs, &holders).as_deref(), expected, "{holders:?}");
    }
}
