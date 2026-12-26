// codechi:test rit
use super::*;
use cjin_store::{History, Observed, Observations, SavedRun};

#[path = "../support/forget_repo.rs"]
mod forget_repo;
#[path = "../support/seed.rs"]
mod seed;
#[path = "../support/forget_command.rs"]
mod forget_command;
#[path = "../support/forget.rs"]
mod forget_once;

use self::forget_once::forget;
use forget_command::forget_command;
use forget_repo::forget_repo;
use seed::seed;

#[test]
fn forget_judges_every_matching_registration_together_and_clears_only_an_error_or_a_dispute() {
    let (fixture, repo, id) = doc_test_repo();
    add_pytest_runner(repo.path());
    for (test, outcomes, cleared) in [
        ("p:tests/test_forget.py::test_error", &[("k", "error")][..], true),
        ("p:tests/test_forget.py::test_disputed", &[("k", "pass"), ("k", "fail")], true),
        ("p:tests/test_forget.py::test_split", &[("k", "pass"), ("other", "fail")], true),
        ("p:tests/test_forget.py::test_fail", &[("k", "fail"), ("other", "fail")], false),
        ("p:tests/test_forget.py::test_pass", &[("k", "pass")], false),
    ] {
        let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
        for (key, outcome) in outcomes {
            db.save_run(&SavedRun {
                test, key, rows: &[], duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
            }).unwrap();
        }
        drop(db);
        let out = forget_command(&fixture, repo.path()).args([test, "--because", "flaky machine"]).output().unwrap();
        assert_eq!(out.status.code(), Some(if cleared { 0 } else { 4 }), "{test}: {out:?}");
        let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
        let left = db.observations_of(&[test.to_string()]).unwrap();
        assert_eq!(left.is_empty(), cleared, "{test}");
        if !cleared {
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(stderr.contains("forget clears only an error or a dispute"), "{out:?}");
            assert_eq!(
                stderr.lines().rfind(|line| !line.is_empty()),
                Some("cjin: tool fault: not-forgettable; slower path: prove after the change"),
                "{test}"
            );
        }
    }
}

#[test]
fn forget_clears_an_error_when_the_default_base_cannot_be_read() {
    let (fixture, repo, id) = forget_repo();
    for args in [
        &["checkout", "-q", "--orphan", "other"][..],
        &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "unrelated"],
        &["checkout", "-q", "main"],
        &["config", "branch.main.remote", "."],
        &["config", "branch.main.merge", "refs/heads/other"],
    ] {
        let out = std::process::Command::new("git").current_dir(repo.path()).args(args).output().unwrap();
        assert!(out.status.success(), "git {args:?}: {out:?}");
    }
    add_pytest_runner(repo.path());
    let test = "p:tests/test_forget.py::test_base_error";
    seed(&fixture, &id, test, &[("k", "error")], "");
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observation of"), "{out:?}");
    assert!(fixture.store(&id).observations_of(&[test.to_string()]).unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn forget_does_not_ask_ting_about_a_cargo_test() {
    use std::os::unix::fs::PermissionsExt;

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/test/lib::example";
    seed(&fixture, &id, test, &[("cargo-v3:k", "error")], "");
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("ccting");
    let marker = dir.path().join("called");
    std::fs::write(&script, format!("#!/bin/sh\necho called >> '{}'\nexit 1\n", marker.display())).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let out = forget_command(&fixture, repo.path()).env("CJIN_CCTING", &script)
        .args([test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observation of"), "{out:?}");
    assert!(!marker.exists(), "Ting was invoked");
}

#[test]
fn forget_exits_one_when_holding_keys_listing_hits_a_cargo_build_stop() {
    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/unit/a::example";
    seed(&fixture, &id, test, &[("cargo-v3:k", "error")], "");
    std::fs::write(repo.path().join("a/Cargo.toml"), "[package]\nname = 'a'\nversion =\n").unwrap();
    let out = forget_command(&fixture, repo.path()).env("CARGO", env!("CARGO"))
        .env("CARGO_NET_OFFLINE", "true").args([test, "--because", "build repaired"]).output().unwrap();
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("error:") && text.contains("Cargo.toml"), "{text}");
    assert!(!text.contains("tool fault: internal"), "{text}");
}

#[test]
fn forget_without_because_reports_usage() {
    let (fixture, repo, _) = forget_repo();
    let out = forget_command(&fixture, repo.path()).arg("p:x").output().unwrap();
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    assert_eq!(
        String::from_utf8_lossy(&out.stderr).lines().rfind(|line| !line.is_empty()),
        Some("cjin: tool fault: usage; slower path: cjin forget --help")
    );
}

#[test]
fn forget_changes_nothing_without_a_result() {
    let (fixture, repo, id) = forget_repo();
    add_pytest_runner(repo.path());
    seed(&fixture, &id, "p:tests/test_forget.py::test_skip", &[("k", "error")], "the runner did not run exactly one test: 1 skipped in 0.01s");
    for (test, remaining) in [("p:tests/test_forget.py::test_skip", 1), ("p:tests/test_forget.py::test_missing", 0)] {
        let out = forget(&fixture, repo.path(), test);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert_eq!(String::from_utf8_lossy(&out.stdout), format!("{test} has no result on this tree; nothing to forget.\n"));
        let db = fixture.store(&id);
        assert_eq!(db.observations_of(&[test.to_string()]).unwrap().len(), remaining, "{test}");
        assert!(db.findings().unwrap().is_empty(), "{test}");
    }
}

#[test]
fn forget_clears_the_error_and_leaves_a_skip_beside_it() {
    let (fixture, repo, id) = forget_repo();
    add_pytest_runner(repo.path());
    let test = "p:tests/test_forget.py::test_mixed";
    seed(&fixture, &id, test, &[("k", "error"), ("other", "skipped")], "");
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observation of"), "{out:?}");
    let left = fixture.store(&id).observations_of(&[test.to_string()]).unwrap();
    assert_eq!(left.keys().map(|(_, key)| key.as_str()).collect::<Vec<_>>(), ["other"]);
}

#[cfg(unix)]
#[test]
fn forget_told_to_stop_while_pruning_says_what_it_forgot_then_one_stop_line() {
    use std::os::unix::fs::PermissionsExt;

    let (fixture, repo, id) = forget_repo();
    add_pytest_runner(repo.path());
    let test = "p:tests/test_forget.py::test_error";
    seed(&fixture, &id, test, &[("k", "error")], "");

    let git = std::process::Command::new("sh").args(["-c", "command -v git"]).output().unwrap();
    assert!(git.status.success(), "{git:?}");
    let git = std::fs::canonicalize(String::from_utf8(git.stdout).unwrap().trim()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let script = dir.path().join("git");
    std::fs::write(&script, "#!/bin/sh\nworktree=0\nlist=0\nfor arg in \"$@\"; do\n  case \"$arg\" in\n    worktree) worktree=1 ;;\n    list) list=1 ;;\n  esac\ndone\nif [ \"$worktree\" = 1 ] && [ \"$list\" = 1 ]; then\n  kill -INT \"$PPID\"\n  exec sleep 5\nfi\nexec \"$CJIN_TEST_REAL_GIT\" \"$@\"\n").unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    let path = std::env::var_os("PATH").unwrap();
    let path = std::env::join_paths(std::iter::once(dir.path().to_path_buf()).chain(std::env::split_paths(&path))).unwrap();
    let out = forget_command(&fixture, repo.path()).env("PATH", path).env("CJIN_TEST_REAL_GIT", git)
        .args([test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(5), "{out:?}");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.lines().any(|line| line == "forgot 1 observation of p:tests/test_forget.py::test_error."), "{out:?}");
    let last = stdout.lines().rfind(|line| !line.trim().is_empty()).unwrap();
    let told = "Jin was told to stop; it ended 1 run and launched nothing more. What finished is saved. Repeat the same command.";
    assert_eq!(last, told, "{out:?}");
    let told_index = stdout.lines().position(|line| line.starts_with("Jin was told to stop; ")).unwrap();
    let run_index = stdout.lines().position(|line| line.contains("because Jin was told to stop")
        && !line.starts_with("Jin was told to stop; "));
    assert!(matches!(run_index, Some(index) if index < told_index), "{out:?}");
    assert_eq!(stdout.lines().filter(|line| line.starts_with("Jin was told to stop; ")).count(), 1, "{out:?}");
    assert!(fixture.store(&id).observations_of(&[test.to_string()]).unwrap().is_empty());

    let repeat = forget(&fixture, repo.path(), test);
    assert_eq!(repeat.status.code(), Some(0), "{repeat:?}");
    assert!(String::from_utf8_lossy(&repeat.stdout).contains("has no result on this tree; nothing to forget."), "{repeat:?}");
}

#[test]
fn forget_clears_the_error_of_a_test_no_runner_takes_beside_its_pass() {
    let (fixture, repo, id) = forget_repo();
    let test = "p:tests/test_forget.py::test_error";
    seed(&fixture, &id, test, &[("k", "error"), ("other", "pass")], "");
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observation of"), "{out:?}");
    assert!(!String::from_utf8_lossy(&out.stderr).contains("forget clears only"), "{out:?}");
    let left = fixture.store(&id).observations_of(&[test.to_string()]).unwrap();
    assert_eq!(left.keys().map(|(_, key)| key.as_str()).collect::<Vec<_>>(), ["other"]);
}

#[test]
fn forget_never_combines_results_recorded_for_different_code_into_a_dispute() {
    let (fixture, repo, id) = forget_repo();
    add_pytest_runner(repo.path());
    let file = "crates/cjin/Cargo.toml";
    let now = cjin_rows::blob_id(&std::fs::read(repo.path().join(file)).unwrap());
    let db = fixture.store(&id);
    let test = "p:tests/test_forget.py::test_claimed";
    for (key, hash, outcome) in [("before", "an earlier content", "pass"), ("now", now.as_str(), "fail")] {
        let rows = [cjin_rows::Row::new(cjin_rows::CLAIM, file, hash)];
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(4), "a pass of other code and a failure of this code made a dispute: {out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("has a fail"), "{out:?}");
    assert_eq!(fixture.store(&id).observations_of(&[test.to_string()]).unwrap().len(), 2);
}

#[test]
fn forget_needs_every_claim_the_newest_result_carries_before_it_combines_results() {
    let (fixture, repo, id) = forget_repo();
    add_pytest_runner(repo.path());
    let claim = |file: &str| cjin_rows::Row::new(cjin_rows::CLAIM, file, cjin_rows::blob_id(&std::fs::read(repo.path().join(file)).unwrap()));
    let (a, b) = (claim("crates/cjin/Cargo.toml"), claim("crates/cjin-procedure/Cargo.toml"));
    let db = fixture.store(&id);
    let test = "p:tests/test_forget.py::test_wider";
    for (key, rows, outcome) in [("older", vec![a.clone()], "pass"), ("newer", vec![a, b], "fail")] {
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(4), "a pass that never saw a file disputed a failure that did: {out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("has a fail"), "{out:?}");
    assert_eq!(fixture.store(&id).observations_of(&[test.to_string()]).unwrap().len(), 2);
}

fn two_errors(test: &str) -> (Fixture, tempfile::TempDir, String) {
    let (fixture, repo, id) = forget_repo();
    add_pytest_runner(repo.path());
    let claim = |file: &str| cjin_rows::Row::new(cjin_rows::CLAIM, file, cjin_rows::blob_id(&std::fs::read(repo.path().join(file)).unwrap()));
    let db = fixture.store(&id);
    for (key, file) in [("old", "crates/cjin/Cargo.toml"), ("new", "crates/cjin-procedure/Cargo.toml")] {
        let rows = [claim(file)];
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    (fixture, repo, id)
}

fn delete_inputs(sql: &rusqlite::Connection, test: &str, key: &str) {
    let gone = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key=?2)";
    assert_eq!(sql.execute(gone, [test, key]).unwrap(), 1);
}

#[test]
fn forget_clears_only_the_readable_error_when_the_newest_key_is_unusable() {
    use cjin_store::{Newest, RegistrationIndex};

    let test = "p:tests/test_forget.py::test_gone";
    let (fixture, repo, id) = two_errors(test);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    delete_inputs(&sql, test, "new");
    drop(sql);
    let newest = fixture.store(&id).registrations_of(&[test.into()]).unwrap().latest_key;
    assert_eq!(newest.get(test), Some(&Newest::Unusable("new".into())));
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("forgot 1 observation of {test}.\n"));
    let said = format!("cjin: {test}: a stored record cannot be read (unreadable inputs); nothing forgotten for it, and the next prove runs it.");
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().collect::<Vec<_>>(), [said]);
    let db = fixture.store(&id);
    let left = db.observations_of(&[test.into()]).unwrap();
    assert_eq!(left.len(), 1);
    assert!(matches!(&left[&(test.into(), "new".into())], Observed::Missing(h) if h.readable.is_empty() && h.unread.len() == 1));
    assert_eq!(db.findings().unwrap().len(), 1);
}

#[test]
fn forget_leaves_tied_unreadable_errors_and_names_the_reason_once() {
    let test = "p:tied";
    let (fixture, repo, id) = two_errors(test);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE registrations SET time = 1700000000000 WHERE test=?1", [test]).unwrap(), 2);
    for key in ["new", "old"] {
        delete_inputs(&sql, test, key);
    }
    drop(sql);
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "p:tied has no result on this tree; nothing to forget.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:tied: a stored record cannot be read (unreadable inputs); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said], "{stderr}");
    let left = fixture.store(&id).observations_of(&[test.into()]).unwrap();
    for key in ["new", "old"] {
        assert!(left.contains_key(&(test.into(), key.into())));
    }
}

#[test]
fn forget_leaves_unreadable_time_and_inputs_and_names_each_reason_in_key_order() {
    let test = "p:reasons";
    let (fixture, repo, id) = two_errors(test);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE registrations SET time = 'never' WHERE test=?1 AND key='new'", [test]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE observations SET time = 'never' WHERE test=?1 AND key='new'", [test]).unwrap(), 1);
    delete_inputs(&sql, test, "old");
    drop(sql);
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [
        "cjin: p:reasons: a stored record cannot be read (unreadable time); nothing forgotten for it, and the next prove runs it.",
        "cjin: p:reasons: a stored record cannot be read (unreadable inputs); nothing forgotten for it, and the next prove runs it.",
    ], "{stderr}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "p:reasons has no result on this tree; nothing to forget.\n");
    let db = fixture.store(&id);
    let left = db.observations_of(&[test.into()]).unwrap();
    assert_eq!(left.len(), 2);
    assert!(matches!(&left[&(test.into(), "new".into())], Observed::Missing(_)));
    assert!(matches!(&left[&(test.into(), "old".into())], Observed::Missing(h) if h.readable.is_empty() && h.unread.len() == 1 && h.unread[0].1 == "unreadable inputs"));
    assert!(db.findings().unwrap().is_empty());
}

fn keyless_error(fixture: &Fixture, id: &str, test: &str) -> String {
    let lost = fixture.store(id).save_run(&SavedRun {
        test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "", caller: "test", group: None,
    }).unwrap();
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET key=X'ff', time=10 WHERE id=?1", [&lost]).unwrap(), 1);
    lost
}

fn assert_keyless_remains(fixture: &Fixture, id: &str, test: &str, lost: String) {
    let left = fixture.store(id).observations_of(&[test.into()]).unwrap();
    assert_eq!(left.len(), 1);
    let Observed::Missing(history) = &left[&(test.into(), String::new())] else { panic!("{left:?}") };
    assert_eq!(history.unread, [(lost, "unreadable key".into())]);
    assert!(history.readable.is_empty());
}

#[test]
fn forget_names_a_keyless_record_at_the_empty_key() {
    let (fixture, repo, id) = forget_repo();
    let test = "p:alone";
    let lost = keyless_error(&fixture, &id, test);
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "p:alone has no result on this tree; nothing to forget.\n");
    assert!(fixture.store(&id).findings().unwrap().is_empty());
    assert_keyless_remains(&fixture, &id, test, lost);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:alone: a stored record cannot be read (unreadable key); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said], "{stderr}");
}

#[test]
fn forget_names_an_older_keyless_record_once_beside_keyed_records() {
    use cjin_store::RegistrationIndex;

    let (fixture, repo, id) = forget_repo();
    let test = "p:older";
    let lost = keyless_error(&fixture, &id, test);
    seed(&fixture, &id, test, &[("k", "error")], "");
    let regs = fixture.store(&id).registrations_of(&[test.into()]).unwrap();
    assert_eq!(regs.unread[test], [(lost.clone(), "unreadable key".into())]);
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "forgot 1 observation of p:older.\n");
    assert_keyless_remains(&fixture, &id, test, lost);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:older: a stored record cannot be read (unreadable key); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said], "{stderr}");
}

#[test]
fn forget_names_a_keyless_record_once_across_keys() {
    let test = "p:keyless";
    let (fixture, repo, id) = two_errors(test);
    let lost = fixture.store(&id).save_run(&SavedRun {
        test, key: "lost", rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "", caller: "test", group: None,
    }).unwrap();
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=20, outcome='skipped' WHERE test=?1 AND key!='lost'", [test]).unwrap(), 2);
    assert_eq!(sql.execute("UPDATE observations SET key=X'ff', time=30 WHERE id=?1", [&lost]).unwrap(), 1);
    delete_inputs(&sql, test, "new");
    drop(sql);
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "p:keyless has no result on this tree; nothing to forget.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:keyless: a stored record cannot be read (unreadable key; unreadable inputs); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said], "{stderr}");
    let db = fixture.store(&id);
    let left = db.observations_of(&[test.into()]).unwrap();
    assert!(db.findings().unwrap().is_empty());
    assert_eq!(left.len(), 2);
    for key in ["new", "old"] {
        let Observed::Missing(history) = &left[&(test.into(), key.into())] else { panic!("{left:?}") };
        assert_eq!(history.unread.last(), Some(&(lost.clone(), "unreadable key".into())));
        if key == "new" {
            assert_eq!(history.unread.len(), 2);
            assert_eq!(history.unread[0].1, "unreadable inputs");
            assert!(history.readable.is_empty());
        } else {
            assert_eq!(history.unread.len(), 1);
            assert_eq!(history.readable.len(), 1);
        }
    }
}

#[test]
fn forget_clears_an_error_cut_off_by_a_newer_keyless_record() {
    let (fixture, repo, id) = forget_repo();
    let test = "p:cut";
    seed(&fixture, &id, test, &[("old", "error")], "failed");
    let lost = keyless_error(&fixture, &id, test);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET time=5 WHERE key='old'", []).unwrap(), 1);
    drop(sql);
    let before = fixture.store(&id).observations_of(&[test.into()]).unwrap();
    assert!(matches!(&before[&(test.into(), "old".into())], Observed::Missing(h) if h.readable.len() == 1));
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "forgot 1 observation of p:cut.\n");
    let said = "cjin: p:cut: a stored record cannot be read (unreadable key); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().collect::<Vec<_>>(), [said]);
    assert_keyless_remains(&fixture, &id, test, lost);
}

const GOVERNOR: &str = "\n\n\n\n\n\n\n\n\n\n\n\n/// ```\n/// assert_eq!(2 + 2, 4);\n/// ```\npub struct Governor;\n";

fn add_pytest_runner(repo: &std::path::Path) {
    let config = repo.join("jin.toml");
    let current = std::fs::read_to_string(&config).unwrap();
    std::fs::write(config, format!("{current}\n[[runner]]\nname = 'p'\nkind = 'pytest'\nroots = ['tests']\n")).unwrap();
    std::fs::create_dir_all(repo.join("tests")).unwrap();
    let tests = ["error", "disputed", "split", "fail", "pass", "base_error", "skip", "missing", "mixed", "claimed", "wider", "gone", "unreadable"]
        .iter().map(|name| format!("def test_{name}():\n    pass\n\n")).collect::<String>();
    std::fs::write(repo.join("tests/test_forget.py"), tests).unwrap();
}

fn doc_test_repo() -> (Fixture, tempfile::TempDir, String) {
    let fixture = Fixture::new();
    let repo = throwaway_repo(&[
        ("jin.toml", "levels = ['zut', 'zit', 'rit']\n[[runner]]\nname = 'rs'\nkind = 'cargo'\nroots = ['a']\n[[zone]]\nname = 'a'\npaths = ['a']\n[[zone]]\nname = 'b'\npaths = ['b']\n"),
        ("a/Cargo.toml", "[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n"),
        ("a/Cargo.lock", "version = 4\n\n[[package]]\nname = 'a'\nversion = '0.1.0'\n"),
        ("a/src/lib.rs", "pub mod governor;\n"),
        ("a/src/governor.rs", GOVERNOR),
        ("b/src.rs", "source"),
        ("b/notes.txt", "before"),
    ]);
    let id = cjin_repo_git::open_repo(repo.path()).unwrap().id;
    (fixture, repo, id)
}

#[test]
fn forget_clears_a_stored_doc_test_error_prove_still_answers() {
    use cjin_repo::Repository;
    use cjin_rows::{blob_id, group_row, Row, NODE, WT};
    use std::fs;

    let (fixture, repo, id) = doc_test_repo();
    let governor = format!("{GOVERNOR}\n");
    fs::write(repo.path().join("a/src/governor.rs"), &governor).unwrap();
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let test = "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)";
    let members = [Row::new(WT, "a/src/governor.rs", blob_id(governor.as_bytes())), Row::new(WT, "b/src.rs", blob_id(b"source"))];
    let group = group_row("cargo:a/doc/lib", &members);
    let zone_hash = cjin_repo_git::Git.file_states(repo.path()).unwrap().code_hash(&["a".into()]);
    let rows = [
        group.clone(), Row::new(WT, "b/notes.txt", blob_id(b"before")), Row::new(NODE, "zone:a", zone_hash),
        Row::new(WT, "a/Cargo.toml", blob_id(b"[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n")),
        Row::new(WT, "Cargo.toml", "-"),
        Row::new(WT, ".cargo/config.toml", "-"),
        Row::new(WT, ".cargo/config", "-"),
    ];
    db.save_run(&SavedRun {
        test, key: "cargo-v3:k", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "",
        caller: "test", group: Some(("cargo:a/doc/lib", &group.hash, &members)),
    }).unwrap();
    drop(db);
    fs::write(repo.path().join("b/notes.txt"), "after").unwrap();

    let prove = || {
        let out = fixture.command().current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
            .env("CJIN_CCTING", fixture.0.join("ccting-not-installed"))
            .env("CARGO_NET_OFFLINE", "true")
            .args(["prove", "--level", "zut", "--zone", "a", "--json"]).output().unwrap();
        serde_json::from_slice::<serde_json::Value>(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"))
    };
    let before = prove();
    assert!(before["tests"].as_array().unwrap().iter().any(|row|
        row["test"] == test && row["answered"] == true && row["outcome"] == "error"), "{before}");
    assert_eq!(before["ran"], 0, "{before}");

    let out = forget_command(&fixture, repo.path()).args([test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observation of"), "stdout: {}", String::from_utf8_lossy(&out.stdout));
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    drop(db);
    let after = prove();
    assert!(after["tests"].as_array().unwrap().iter().any(|row|
        row["test"] == test && row["answered"] == false && row["outcome"] != "unproven"), "{after}");
    assert!(after["ran"].as_u64().unwrap() > 0, "{after}");
}

#[test]
fn forget_clears_the_older_error_under_an_unreadable_newest_record() {
    for (damage, reason) in [
        (Some("UPDATE observations SET outcome='unknown' WHERE id=?1"), "unknown outcome"),
        (Some("DELETE FROM outputs WHERE id=?1"), "its output cannot be read"),
        (None, "unreadable inputs"),
    ] {
        check_older_error(damage, reason);
    }
}

fn check_older_error(damage: Option<&str>, reason: &str) {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/lib::src/governor.rs - governor::Governor (line 13)";
    let governor = format!("{GOVERNOR}\n");
    std::fs::write(repo.path().join("a/src/governor.rs"), &governor).unwrap();
    let rows = [Row::new(WT, "a/src/governor.rs", blob_id(governor.as_bytes()))];
    let run = SavedRun {
        test, key: "cargo-v3:k", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "failed",
        caller: "test", group: None,
    };
    let db = fixture.store(&id);
    let older = if damage.is_none() {
        db.save_run(&SavedRun { key: "old", rows: &[], ..run }).unwrap()
    } else {
        db.save_run(&run).unwrap()
    };
    let newer = db.save_run(&run).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    for (id, time) in [(&older, 10), (&newer, 20)] {
        assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (id, time)).unwrap(), 1);
    }
    if let Some(statement) = damage {
        assert_eq!(sql.execute(statement, [&newer]).unwrap(), 1);
    } else {
        delete_inputs(&sql, test, run.key);
    }
    drop(sql);
    if damage.is_none() {
        use cjin_store::{Newest, RegistrationIndex};
        let newest = fixture.store(&id).registrations_of(&[test.into()]).unwrap().latest_key;
        assert_eq!(newest.get(test), Some(&Newest::Unusable(run.key.into())));
        let regs = fixture.store(&id).registrations_of(&[test.into()]).unwrap();
        assert_eq!(regs.missing[test]["old"], "unreadable inputs");
        assert!(!regs.unreadable_inputs[test].contains("old"));
    }

    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), format!("forgot 1 observation of {test}.\n"));
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = format!("cjin: {test}: a stored record cannot be read ({reason}); \
                        nothing forgotten for it, and the next prove runs it.");
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said.as_str()], "{stderr}");
    let db = fixture.store(&id);
    let left = db.observations_of(&[test.into()]).unwrap();
    assert_eq!(db.findings().unwrap().len(), 1);
    drop(db);
    if reason == "unknown outcome" {
        assert!(left.is_empty(), "{left:?}");
    } else {
        assert_eq!(left.len(), 1);
        let remaining = &left[&(test.into(), run.key.into())];
        if damage.is_none() {
            let Observed::Missing(history) = remaining else { panic!("{remaining:?}") };
            assert_eq!(history.unread, [(newer, "unreadable inputs".into())]);
            assert!(history.readable.is_empty());
        } else {
            assert!(matches!(remaining, Observed::Read(rows) if rows.len() == 1 && rows[0].id == newer));
        }
    }

    let out = fixture.command().current_dir(repo.path()).env("CJIN_CONFIG", repo.path().join("jin.toml"))
        .env("CJIN_CCTING", fixture.0.join("ccting-not-installed"))
        .env("CARGO_NET_OFFLINE", "true")
        .args(["prove", "--level", "zut", "--zone", "a", "--json"]).output().unwrap();
    let after: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert!(after["tests"].as_array().unwrap().iter().any(|row|
        row["test"] == test && row["answered"] == false && row["outcome"] != "unproven"), "{after}");
    assert!(after["ran"].as_u64().unwrap() > 0, "{after}");
}

#[test]
fn forget_clears_an_error_stored_on_code_that_changed_since() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let rows = [Row::new(WT, "a/src/governor.rs", blob_id(GOVERNOR.as_bytes()))];
    db.save_run(&SavedRun {
        test, key: "cargo-v3:k", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "",
        caller: "test", group: None,
    }).unwrap();
    drop(db);
    std::fs::write(repo.path().join("a/src/governor.rs"), "changed").unwrap();

    let out = forget_command(&fixture, repo.path()).args([test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 1 observation of"), "stdout: {}", String::from_utf8_lossy(&out.stdout));
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
}

fn readable_len(observed: &Observed) -> usize {
    match observed {
        Observed::Read(rows) => rows.len(),
        Observed::Missing(history) => panic!("expected readable observations, got {history:?}"),
    }
}

macro_rules! forget_cargo_pass_chain_cases {
    ($(($name:ident, $with_chain:expr, $exit:expr, $error_kept:expr)),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                use cjin_rows::{blob_id, Row, WT};

                let (fixture, repo, id) = doc_test_repo();
                let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
                let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
                for (key, hash, outcome) in [("cargo-v3:old", blob_id(b"older"), "error"), ("cargo-v3:now", blob_id(GOVERNOR.as_bytes()), "pass")] {
                    let mut rows = vec![Row::new(WT, "a/src/governor.rs", hash)];
                    if outcome == "error" || $with_chain {
                        rows.extend([
                            Row::new(WT, "a/Cargo.toml", blob_id(b"[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n")),
                            Row::new(WT, "Cargo.toml", "-"),
                            Row::new(WT, ".cargo/config.toml", "-"),
                            Row::new(WT, ".cargo/config", "-"),
                        ]);
                    }
                    db.save_run(&SavedRun {
                        test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
                    }).unwrap();
                }
                drop(db);

                let out = forget_command(&fixture, repo.path()).args([test, "--because", "build repaired"]).output().unwrap();
                assert_eq!(out.status.code(), Some($exit), "{out:?}");
                if $error_kept {
                    let stderr = String::from_utf8_lossy(&out.stderr);
                    assert!(stderr.contains("forget clears only an error or a dispute"), "{out:?}");
                    assert_eq!(stderr.lines().rfind(|line| !line.is_empty()), Some("cjin: tool fault: not-forgettable; slower path: prove after the change"));
                }
                let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
                let left = db.observations_of(&[test.to_string()]).unwrap();
                assert_eq!(left.values().map(readable_len).sum::<usize>(), if $error_kept { 2 } else { 1 });
                assert_eq!(left.contains_key(&(test.to_string(), "cargo-v3:old".to_string())), $error_kept);
                assert!(left.contains_key(&(test.to_string(), "cargo-v3:now".to_string())));
            }
        )+
    };
}

forget_cargo_pass_chain_cases!(
    (forget_refuses_while_a_pass_holds_beside_an_error_on_other_code, true, 4, true),
    (forget_clears_an_error_beside_a_pass_missing_cargo_chain_rows, false, 0, false),
);

#[test]
fn forget_says_once_which_results_it_cannot_read() {
    let (fixture, repo, id) = doc_test_repo();
    add_pytest_runner(repo.path());
    let test = "p:tests/test_forget.py::test_unreadable";
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let ids: Vec<_> = ["first", "second"].iter().map(|key| db.save_run(&SavedRun {
        test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    }).unwrap()).collect();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    for result in &ids {
        assert_eq!(sql.execute("DELETE FROM outputs WHERE id = ?1", [result]).unwrap(), 1);
    }
    drop(sql);
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let observations = db.observations_of(&[test.to_string()]).unwrap();
    for seen in observations.values() {
        let Observed::Read(rows) = seen else { panic!("{seen:?}") };
        assert!(matches!(cjin_store::counted(rows, |id| db.output_for(id)).unwrap(), cjin_store::Counted::Missing(_)));
    }
    drop(db);
    let out = forget_command(&fixture, repo.path()).args([test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("has no result on this tree; nothing to forget."), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = format!("cjin: {test}: a stored record cannot be read (its output cannot be read); nothing forgotten for it, and the next prove runs it.");
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said.as_str()], "{stderr}");
    assert!(!stderr.contains("newest"), "{stderr}");
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    assert_eq!(db.observations_of(&[test.to_string()]).unwrap().values().map(readable_len).sum::<usize>(), 2);
}

#[test]
fn forget_clears_the_read_error_and_names_the_older_unreadable_record() {
    let (fixture, repo, id) = forget_repo();
    let test = "p:older-unreadable";
    let db = fixture.store(&id);
    let run = SavedRun {
        test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    };
    let older = db.save_run(&run).unwrap();
    db.save_run(&run).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id=?1", [&older]).unwrap(), 1);
    drop(sql);

    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "forgot 1 observation of p:older-unreadable.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:older-unreadable: a stored record cannot be read (its output cannot be read); \
                nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said], "{stderr}");
    let left = fixture.store(&id).observations_of(&[test.into()]).unwrap();
    assert!(matches!(left.get(&(test.into(), "k".into())), Some(Observed::Read(rows)) if rows.len() == 1 && rows[0].id == older));
}

#[test]
fn forget_names_each_unreadable_output_reason_on_one_key_once_newest_first() {
    let (fixture, repo, id) = forget_repo();
    let test = "p:outputs";
    let db = fixture.store(&id);
    let run = SavedRun {
        test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    };
    let oldest = db.save_run(&run).unwrap();
    let older = db.save_run(&run).unwrap();
    let newer = db.save_run(&run).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    for (id, time) in [(&oldest, 10), (&older, 20), (&newer, 30)] {
        assert_eq!(sql.execute("UPDATE observations SET time=?2 WHERE id=?1", (id, time)).unwrap(), 1);
    }
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id=?1", [oldest]).unwrap(), 1);
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id=?1", [older]).unwrap(), 1);
    assert_eq!(sql.execute("UPDATE outputs SET text=X'00ff' WHERE id=?1", [newer]).unwrap(), 1);
    drop(sql);

    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "p:outputs has no result on this tree; nothing to forget.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:outputs: a stored record cannot be read (its output cannot be decoded; \
                its output cannot be read); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said], "{stderr}");
    let db = fixture.store(&id);
    let left = db.observations_of(&[test.into()]).unwrap();
    assert!(matches!(left.get(&(test.into(), "k".into())), Some(Observed::Read(rows)) if rows.len() == 3));
    assert!(db.findings().unwrap().is_empty());
}

#[test]
fn forget_says_once_which_result_has_an_unknown_outcome() {
    let (fixture, repo, id) = doc_test_repo();
    let test = "p:unknown";
    let db = fixture.store(&id);
    db.save_run(&SavedRun {
        test, key: "k", rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    }).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET outcome = 'unknown' WHERE test = ?1 AND key = 'k'", [test]).unwrap(), 1);
    drop(sql);

    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "p:unknown has no result on this tree; nothing to forget.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:unknown: a stored record cannot be read (unknown outcome); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| *line == said).count(), 1, "{stderr}");
    assert!(!stderr.contains("the newest result of"), "{stderr}");
    let db = fixture.store(&id);
    let observed = db.observations_of(&[test.into()]).unwrap();
    assert_unknown_outcome(&observed[&(test.into(), "k".into())]);
    assert!(db.findings().unwrap().is_empty());
}

#[test]
fn forget_names_a_missing_reason_once_and_clears_a_readable_error() {
    let (fixture, repo, id) = doc_test_repo();
    let test = "p:multiple-unknown";
    seed(&fixture, &id, test, &[("first", "error"), ("second", "error"), ("readable", "error")], "failed");
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    for key in ["first", "second"] {
        assert_eq!(sql.execute("UPDATE observations SET outcome = 'unknown' WHERE test = ?1 AND key = ?2", [test, key]).unwrap(), 1);
    }
    drop(sql);

    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "forgot 1 observation of p:multiple-unknown.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:multiple-unknown: a stored record cannot be read (unknown outcome); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| *line == said).count(), 1, "{stderr}");
    assert!(!stderr.contains("the newest result of"), "{stderr}");
    let db = fixture.store(&id);
    let left = db.observations_of(&[test.into()]).unwrap();
    assert_eq!(db.findings().unwrap().len(), 1);
    assert!(!left.contains_key(&(test.into(), "readable".into())), "{left:?}");
    for ((_, key), observed) in &left {
        assert!(["first", "second"].contains(&key.as_str()), "{left:?}");
        assert_unknown_outcome(observed);
    }
}

#[test]
fn forget_names_damaged_and_older_records_in_time_order() {
    for (lost, expected) in [
        (true, "unknown outcome; unreadable inputs"),
        (false, "unknown outcome; its output cannot be read"),
    ] {
        let (fixture, repo, id) = forget_repo();
        let test = "p:history";
        let rows = [cjin_rows::Row::new(cjin_rows::WT, "file", "hash")];
        let run = SavedRun {
            test, key: "k", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
        };
        let older = fixture.store(&id).save_run(&run).unwrap();
        let newer = fixture.store(&id).save_run(&run).unwrap();
        let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
        assert_eq!(sql.execute("UPDATE observations SET time=10 WHERE id=?1", [&older]).unwrap(), 1);
        assert_eq!(sql.execute("UPDATE observations SET time=20, outcome='unknown' WHERE id=?1", [&newer]).unwrap(), 1);
        if lost {
            delete_inputs(&sql, test, "k");
        } else {
            assert_eq!(sql.execute("DELETE FROM outputs WHERE id=?1", [&older]).unwrap(), 1);
        }
        drop(sql);
        let out = forget(&fixture, repo.path(), test);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let said = format!("cjin: {test}: a stored record cannot be read ({expected}); nothing forgotten for it, and the next prove runs it.");
        assert_eq!(String::from_utf8_lossy(&out.stderr).lines().collect::<Vec<_>>(), [said]);
        let left = fixture.store(&id).observations_of(&[test.into()]).unwrap();
        let Observed::Missing(h) = &left[&(test.into(), "k".into())] else { panic!("{left:?}") };
        assert_eq!(h.unread.len() + h.readable.len(), 2);
    }
}

#[test]
fn forget_names_the_newest_record_once_when_both_inputs_and_output_are_unreadable() {
    let (fixture, repo, id) = forget_repo();
    let test = "p:both";
    seed(&fixture, &id, test, &[("old", "error")], "failed");
    let file = "crates/cjin/Cargo.toml";
    let claim = cjin_rows::Row::new(cjin_rows::CLAIM, file, cjin_rows::blob_id(&std::fs::read(repo.path().join(file)).unwrap()));
    let result = fixture.store(&id).save_run(&SavedRun {
        test, key: "new", rows: &[claim], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    }).unwrap();
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    let gone = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key='new')";
    assert_eq!(sql.execute(gone, [test]).unwrap(), 1);
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id = ?1", [result]).unwrap(), 1);
    drop(sql);

    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "forgot 1 observation of p:both.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:both: a stored record cannot be read (unreadable inputs); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said], "{stderr}");
    let left = fixture.store(&id).observations_of(&[test.to_string()]).unwrap();
    assert_eq!(left.keys().map(|(_, key)| key.as_str()).collect::<Vec<_>>(), ["new"]);
}

#[test]
fn forget_says_once_which_result_is_unreadable_and_unknown() {
    let (fixture, repo, id) = doc_test_repo();
    let test = "p:unknown-unreadable";
    let claim = cjin_rows::Row::new(cjin_rows::CLAIM, "a/Cargo.toml", cjin_rows::blob_id(&std::fs::read(repo.path().join("a/Cargo.toml")).unwrap()));
    let db = fixture.store(&id);
    db.save_run(&SavedRun {
        test, key: "k", rows: &[claim], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    }).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("UPDATE observations SET outcome = 'unknown' WHERE test = ?1 AND key = 'k'", [test]).unwrap(), 1);
    assert_eq!(sql.execute("DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key='k')", [test]).unwrap(), 1);
    drop(sql);

    let out = fixture.command().current_dir(repo.path()).args(["forget", test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(String::from_utf8_lossy(&out.stdout), "p:unknown-unreadable has no result on this tree; nothing to forget.\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = "cjin: p:unknown-unreadable: a stored record cannot be read (unknown outcome; unreadable inputs); nothing forgotten for it, and the next prove runs it.";
    assert_eq!(stderr.lines().filter(|line| line.contains("a stored record cannot be read")).collect::<Vec<_>>(), [said], "{stderr}");
    assert!(!stderr.contains("the newest result of"), "{stderr}");
}

#[test]
fn forget_names_an_unreadable_result_stored_on_other_code() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let rows = [Row::new(WT, "a/src/governor.rs", blob_id(b"older"))];
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    let result = db.save_run(&SavedRun {
        test, key: "cargo-v3:old", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "failed",
        caller: "test", group: None,
    }).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)))).unwrap();
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id = ?1", [&result]).unwrap(), 1);
    drop(sql);

    let out = forget_command(&fixture, repo.path()).args([test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("has no result on this tree; nothing to forget."), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let said = format!("cjin: {test}: a stored record cannot be read (its output cannot be read); nothing forgotten for it, and the next prove runs it.");
    assert_eq!(stderr.lines().filter(|line| line.contains(test)).collect::<Vec<_>>(), [said.as_str()], "{stderr}");
    assert!(!stderr.contains("newest"), "{stderr}");
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    assert_eq!(db.observations_of(&[test.to_string()]).unwrap().values().map(readable_len).sum::<usize>(), 1);
}

#[test]
fn forget_clears_a_held_pass_beside_a_held_error_on_the_current_code() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let rows = [
        Row::new(WT, "a/src/governor.rs", blob_id(GOVERNOR.as_bytes())),
        Row::new(WT, "a/Cargo.toml", blob_id(b"[package]\nname = 'a'\nversion = '0.1.0'\nedition = '2021'\n")),
        Row::new(WT, "Cargo.toml", "-"),
        Row::new(WT, ".cargo/config.toml", "-"),
        Row::new(WT, ".cargo/config", "-"),
    ];
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    for (key, outcome) in [("cargo-v3:a", "pass"), ("cargo-v3:b", "error")] {
        db.save_run(&SavedRun {
            test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
        }).unwrap();
    }
    drop(db);

    let out = forget_command(&fixture, repo.path()).args([test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 2 observations"), "{out:?}");
    let db = cjin_store_db::open_store(&fixture.0, cjin_store_db::repo_folder_name(&id, cfg!(windows)), &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    assert_eq!(db.findings().unwrap().len(), 1);
}
