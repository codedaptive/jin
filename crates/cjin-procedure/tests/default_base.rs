// codechi:test rit
mod stand_ins;
use cjin_procedure::DefaultBase::{ForkPoint, Head};
use stand_ins::Repo;

#[test]
fn reports_the_default_base_without_changing_the_exit() {
    let mut failures = Vec::new();
    for (base, line) in [
        (ForkPoint("abc123".into()), "no upstream: taken against the fork point from develop (abc123); give --base <rev> to take another"),
        (Head, "no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work"),
    ] {
        for (edit, plan, uncovered) in [(true, false, false), (false, false, false), (true, true, false), (false, true, false), (true, false, true), (true, true, true)] {
            let mut repo = Repo::new();
            if uncovered {
                repo.roots.retain(|root| root != "b");
            }
            if edit {
                repo.edit(if uncovered { "b/lib.rs" } else { "a/src.py" }, "2");
            }
            repo.default_base = Some(base.clone());
            let (report, result) = repo.prove("zut", None, plan, false);
            let said = plan || uncovered || repo.said.lock().unwrap().iter().any(|s| s.contains(line));
            repo.default_base = None;
            let (plain, control) = repo.prove("zut", None, plan, false);
            let unchanged = report.findings.iter().any(|s| s.contains("nothing changed against"));
            let text = report.text();
            let mut ending = text.lines().rev();
            if uncovered {
                assert_eq!(report.exit, 4, "{text}");
                assert!(report.size.as_ref().is_some_and(|s| s.contains("not yet known")), "{text}");
                assert!(ending.next().unwrap().starts_with("tool fault: no-runner; slower path: "), "{text}");
            }
            if result.is_err() || control.is_err() || report.exit != plain.exit || !said
                || !report.size.as_ref().is_some_and(|s| s.contains(line))
                || ending.next() != Some(line)
                || (!edit && unchanged != matches!(base, ForkPoint(_)))
                || (!edit && plan && !report.size.as_ref().is_some_and(|s| s.starts_with("size: this proof would run no test;")))
            {
                failures.push(format!("{base:?} edit={edit} plan={plan} uncovered={uncovered} said={said} expected exit {}: {}", plain.exit, report.text()));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
