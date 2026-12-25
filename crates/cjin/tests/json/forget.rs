// codechi:test rit
use super::*;
use cjin_store::{History, Observations, SavedRun};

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
        let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
        for (key, outcome) in outcomes {
            db.save_run(&SavedRun {
                test, key, rows: &[], duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
            }).unwrap();
        }
        drop(db);
        let out = forget_command(&fixture, repo.path()).args([test, "--because", "flaky machine"]).output().unwrap();
        assert_eq!(out.status.code(), Some(if cleared { 0 } else { 4 }), "{test}: {out:?}");
        let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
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
        assert!(String::from_utf8_lossy(&out.stdout).contains("has no result"), "{out:?}");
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
    assert!(last.starts_with("Jin was told to stop; it ended "), "{out:?}");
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

#[test]
fn forget_clears_every_stored_error_when_the_newest_key_is_unusable() {
    use cjin_store::{Newest, RegistrationIndex};
    let (fixture, repo, id) = forget_repo();
    add_pytest_runner(repo.path());
    let claim = |file: &str| cjin_rows::Row::new(cjin_rows::CLAIM, file, cjin_rows::blob_id(&std::fs::read(repo.path().join(file)).unwrap()));
    let db = fixture.store(&id);
    let test = "p:tests/test_forget.py::test_gone";
    for (key, file) in [("old", "crates/cjin/Cargo.toml"), ("new", "crates/cjin-procedure/Cargo.toml")] {
        let rows = [claim(file)];
        let run = SavedRun { test, key, rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "", caller: "test", group: None };
        db.save_run(&run).unwrap();
    }
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, &id)).unwrap();
    let gone = "DELETE FROM input_sets WHERE digest = (SELECT digest FROM input_links WHERE scope='test' AND owner=?1 AND key='new')";
    assert_eq!(sql.execute(gone, [test]).unwrap(), 1);
    drop(sql);
    let newest = fixture.store(&id).registrations_of(&[test.to_string()]).unwrap().latest_key;
    assert_eq!(newest.get(test), Some(&Newest::Unusable));
    let out = forget(&fixture, repo.path(), test);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains(&format!("forgot 2 observations of {test}")), "{out:?}");
    let said = format!("cjin: the newest result of {test} is one Jin cannot read or use (its inputs cannot be read): its result is missing, and an older result never stands in for it.");
    assert_eq!(String::from_utf8_lossy(&out.stderr).lines().filter(|line| *line == said).count(), 1, "{out:?}");
    let db = fixture.store(&id);
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    assert_eq!(db.findings().unwrap().len(), 1);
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
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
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
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    drop(db);
    let after = prove();
    assert!(after["tests"].as_array().unwrap().iter().any(|row|
        row["test"] == test && row["answered"] == false && row["outcome"] != "unproven"), "{after}");
    assert!(after["ran"].as_u64().unwrap() > 0, "{after}");
}

#[test]
fn forget_clears_an_error_stored_on_code_that_changed_since() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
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
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
}

macro_rules! forget_cargo_pass_chain_cases {
    ($(($name:ident, $with_chain:expr, $exit:expr, $error_kept:expr)),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                use cjin_rows::{blob_id, Row, WT};

                let (fixture, repo, id) = doc_test_repo();
                let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
                let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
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
                let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
                let left = db.observations_of(&[test.to_string()]).unwrap();
                assert_eq!(left.values().map(Vec::len).sum::<usize>(), if $error_kept { 2 } else { 1 });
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
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    let ids: Vec<_> = ["first", "second"].iter().map(|key| db.save_run(&SavedRun {
        test, key, rows: &[], duration_ms: 1, platform: "p", outcome: "error", output: "failed", caller: "test", group: None,
    }).unwrap()).collect();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, &id)).unwrap();
    for result in &ids {
        assert_eq!(sql.execute("DELETE FROM outputs WHERE id = ?1", [result]).unwrap(), 1);
    }
    drop(sql);
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    let observations = db.observations_of(&[test.to_string()]).unwrap();
    for seen in observations.values() {
        assert!(matches!(cjin_store::counted(seen, |id| db.output_for(id)).unwrap(), cjin_store::Counted::Missing(_)));
    }
    drop(db);
    let out = forget_command(&fixture, repo.path()).args([test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("has no result on this tree; nothing to forget."), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<_> = stderr.lines().filter(|line| line.contains("are ones Jin cannot read or use (their output cannot be read)")).collect();
    assert_eq!(lines.len(), 1, "{stderr}");
    assert!(lines[0].contains(test) && ids.iter().all(|id| lines[0].contains(id)), "{stderr}");
    assert!(!stderr.contains("newest"), "{stderr}");
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert_eq!(db.observations_of(&[test.to_string()]).unwrap().values().map(Vec::len).sum::<usize>(), 2);
}

#[test]
fn forget_names_an_unreadable_result_stored_on_other_code() {
    use cjin_rows::{blob_id, Row, WT};

    let (fixture, repo, id) = doc_test_repo();
    let test = "rs:a/doc/a::src/governor.rs - Governor (line 13)";
    let rows = [Row::new(WT, "a/src/governor.rs", blob_id(b"older"))];
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    let result = db.save_run(&SavedRun {
        test, key: "cargo-v3:old", rows: &rows, duration_ms: 1, platform: "p", outcome: "error", output: "failed",
        caller: "test", group: None,
    }).unwrap();
    drop(db);
    let sql = rusqlite::Connection::open(cjin_store_db::store_path(&fixture.0, &id)).unwrap();
    assert_eq!(sql.execute("DELETE FROM outputs WHERE id = ?1", [&result]).unwrap(), 1);
    drop(sql);

    let out = forget_command(&fixture, repo.path()).args([test, "--because", "flaky machine"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("has no result on this tree; nothing to forget."), "{out:?}");
    let stderr = String::from_utf8_lossy(&out.stderr);
    let lines: Vec<_> = stderr.lines().filter(|line| line.contains("is one Jin cannot read or use (its output cannot be read)")).collect();
    assert_eq!(lines.len(), 1, "{stderr}");
    assert!(lines[0].contains(test) && lines[0].contains(&result), "{stderr}");
    assert!(!stderr.contains("newest"), "{stderr}");
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert_eq!(db.observations_of(&[test.to_string()]).unwrap().values().map(Vec::len).sum::<usize>(), 1);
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
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    for (key, outcome) in [("cargo-v3:a", "pass"), ("cargo-v3:b", "error")] {
        db.save_run(&SavedRun {
            test, key, rows: &rows, duration_ms: 1, platform: "p", outcome, output: "", caller: "test", group: None,
        }).unwrap();
    }
    drop(db);

    let out = forget_command(&fixture, repo.path()).args([test, "--because", "build repaired"]).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("forgot 2 observations"), "{out:?}");
    let db = cjin_store_db::open_store(&fixture.0, &id, &id, ccsrv_db::OpenMode::Write).unwrap();
    assert!(db.observations_of(&[test.to_string()]).unwrap().is_empty());
    assert_eq!(db.findings().unwrap().len(), 1);
}
