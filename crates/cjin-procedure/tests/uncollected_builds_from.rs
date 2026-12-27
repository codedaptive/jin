// codechi:test zit
mod stand_ins;

use cjin_runner::{RunFault, UncollectedBuild};
use stand_ins::Repo;

#[test]
fn uncollected_binary_selection_follows_build_inputs() {
    let mut failed_rows = Vec::new();
    for (name, answer, file_changed, picked) in [
        ("cannot_tell_picks_the_binary", Some(("a/src.py", UncollectedBuild::CannotTell)), false, true),
        ("builds_from_changed_file_picks_the_binary", Some(("a/src.py", UncollectedBuild::BuiltFrom)), false, true),
        ("builds_from_other_file_is_not_picked", Some(("a/other.py", UncollectedBuild::BuiltFrom)), false, false),
        ("does_not_build_from_changed_file_is_not_picked", Some(("a/src.py", UncollectedBuild::NotBuiltFrom)), false, false),
        ("no_build_judges_the_file_alone", None, false, false),
        ("alone_picks_changed_declared_file", None, true, true),
    ] {
        let row = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            repo.cargo_roots.clear();
            repo.edit("a/src.py", "2");
            repo.base.insert("a/test_broken.py".into(), "1".into());
            repo.edit("a/test_broken.py", if file_changed { "2" } else { "1" });
            if file_changed {
                repo.declared.push(("a/test_broken.py".into(), "zut".into()));
            }
            repo.uncollected = vec![("py:a".into(), "a/test_broken.py".into(), false)];
            if let Some((file, value)) = answer {
                repo.uncollected_builds.insert(("a/test_broken.py".into(), file.into()), value);
            }
            let (report, result) = repo.prove("zit", Some("a"), false, false);
            let finding = "Listing a: pytest could not collect a/test_broken.py:\nImportError";
            if picked {
                assert!(matches!(result, Err(RunFault::Failed(ref text)) if text == &format!("1:{finding}")),
                    "{name}: {result:?}; {}", report.text());
            } else {
                assert!(result.is_ok(), "{name}: {result:?}; {}", report.text());
            }
            assert_eq!(report.findings.iter().filter(|line| line.as_str() == finding).count(),
                if picked { 0 } else { 1 }, "{name}: {}", report.text());
        });
        if row.is_err() {
            failed_rows.push(name);
        }
    }
    assert!(failed_rows.is_empty(), "failed rows: {failed_rows:?}");
}
