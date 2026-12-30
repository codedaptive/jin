// codechi:test zit
mod stand_ins;

use cjin_procedure::{Ask, DefaultBase, World};
use cjin_report::Report;
use stand_ins::Repo;
use std::sync::Mutex;

#[test]
fn prove_reports_default_base() {
    for (name, kind, plan, early, expected) in [
        ("fork", DefaultBase::ForkPoint, false, false, Some("no upstream: taken against the fork point from develop (HEAD); give --base <rev> to take another")),
        ("head", DefaultBase::Head, false, false, Some("no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work")),
        ("given base or upstream", DefaultBase::None, false, false, None),
        ("plan", DefaultBase::ForkPoint, true, false, Some("no upstream: taken against the fork point from develop (HEAD); give --base <rev> to take another")),
        ("early ending", DefaultBase::Head, false, true, Some("no upstream and no develop: taken against HEAD; give --base <rev> to prove committed work")),
    ] {
        let mut repo = Repo::new();
        if early {
            repo.edit("a/src.py", "2");
            repo.ting_fails = Some((stand_ins::Question::Fresh, cjin_ting::TingError::NotReady(cjin_ting::NotReady::Silent(10))));
        }
        let said = Mutex::new(Vec::<String>::new());
        repo.with_world(|world| {
            let say = |line: &str| said.lock().unwrap().push(line.to_owned());
            let world = World { say: &say, ..*world };
            let ask = Ask {
                level: "zut".into(), zone: Some("a".into()), base: "HEAD".into(), commit: "HEAD".into(),
                include_ignored: false, plan, full: !early, because: "asked".into(), jobs: 1,
                default_base: kind,
            };
            let mut report = Report::default();
            let result = cjin_procedure::prove(&world, &repo.store, None, &ask, &mut report).1;
            assert_eq!(result.is_err(), early, "{name}: {result:?}");
            assert_eq!(report.default_base.as_deref(), expected, "{name}");
            let text = report.text();
            let lines: Vec<_> = text.lines().collect();
            if early {
                assert!(report.size.is_none(), "{name}");
                assert_eq!(lines.iter().filter(|line| Some(**line) == expected).count(), 1, "{name}");
                return;
            }
            let size = report.size.as_deref().unwrap();
            assert_eq!(lines.first().copied(), Some(size), "{name}");
            if let Some(line) = expected {
                assert_eq!(lines.get(1).copied(), Some(line), "{name}");
                if !plan {
                    let said = said.lock().unwrap();
                    let at = said.iter().position(|s| s == size).unwrap();
                    assert_eq!(said.get(at + 1).map(String::as_str), Some(line), "{name}");
                }
            } else {
                assert!(!text.contains("no upstream"), "{name}");
                assert!(!said.lock().unwrap().iter().any(|s| s.contains("no upstream")), "{name}");
            }
        });
    }
}
