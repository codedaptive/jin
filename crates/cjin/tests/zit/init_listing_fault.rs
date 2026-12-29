// codechi:test zit

use crate::commit_all::commit_all;
use crate::file_bytes::file_bytes;
use crate::init_command::init_command;
use crate::scratch_ting::ScratchTing;
use crate::write::write;

#[test]
fn init_lists_every_fault_with_first_fault_last_and_its_reason() {
    let mut failed = Vec::new();
    for (case, roots, first, second) in [
        (
            "first fault last",
            "\"tests/a\", \"tests/b\"",
            "the pytest runner's listing failed: py:tests/a: ",
            Some("the pytest runner's listing failed: py:tests/b: "),
        ),
        (
            "fault reason",
            "\"tests/a\"",
            "the pytest runner's listing failed: py:tests/a: cjin-intentionally-missing-python: cjin-intentionally-missing-python --collect-only tests/a: not installed\ncjin: tool fault: tool-missing; slower path: cjin-intentionally-missing-python installed, then the same command",
            None,
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let ting = ScratchTing::new();
            write(top, "src/shop.py", "def value():\n    return 1\n");
            write(top, "tests/a/test_a.py", "def test_a():\n    assert True\n");
            write(top, "tests/b/test_b.py", "def test_b():\n    assert True\n");
            write(top, ".gitignore", ".ccting/\n");
            write(top, "jin.toml", &format!(
                "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = \"cjin-intentionally-missing-python\"\nroots = [{roots}]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src\"]\n"
            ));
            commit_all(top);
            let indexed = ting.call("init", top);
            assert!(indexed.status.success(), "{case}: {indexed:?}");
            let out = init_command(top, &ting).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert_eq!(out.status.code(), Some(4), "{case}: {text}");
            let first_at = text.find(first).unwrap_or_else(|| panic!("{case}: missing {first:?}: {text}"));
            if let Some(second) = second {
                let second_at = text.find(second).unwrap_or_else(|| panic!("{case}: missing {second:?}: {text}"));
                assert!(second_at < first_at, "{case}: {text}");
            }
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(
                stderr.lines().rev().find(|line| !line.trim().is_empty())
                    .is_some_and(|line| line.starts_with("cjin: tool fault: tool-missing;")),
                "{case}: {text}"
            );
            assert!(!text.contains("never guesses them from file names"), "{case}: {text}");
        });
        if result.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}

#[cfg(unix)]
#[test]
fn init_ends_as_a_failed_listing_when_a_failed_collection_writes_an_unreadable_env_line() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop.py", "def value():\n    return 1\n");
    write(top, "tests/a/test_a.py", "def test_a():\n    assert True\n");
    write(top, "tests/a/conftest.py", "print('CJIN_ENV not-json')\nraise RuntimeError('cjin-conftest-boom')\n");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    write(top, "jin.toml", &format!(
        "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"tests/a\"]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src\"]\n",
        serde_json::to_string(&crate::interpreter::interpreter()).unwrap()
    ));
    commit_all(top);
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "stdout={}\nstderr={}",
        String::from_utf8_lossy(&indexed.stdout), String::from_utf8_lossy(&indexed.stderr));
    let before = file_bytes(top, &[".git", ".ccting"]);
    let out = init_command(top, &ting).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "stdout={stdout}\nstderr={stderr}");
    let lines: Vec<&str> = stderr.lines().filter(|line| !line.trim().is_empty()).collect();
    let ending = lines.iter().position(|line| line.starts_with("the pytest runner's listing failed: "))
        .map_or(&[][..], |at| &lines[at..]);
    let expected: [(&str, &str); 7] = [
        ("the pytest runner's listing failed: py:tests/a: Listing tests/a failed (exit 4): CJIN_ENV [", "]"),
        ("ImportError while loading conftest '", "/tests/a/conftest.py'."),
        ("tests/a/conftest.py:2: in <module>", "tests/a/conftest.py:2: in <module>"),
        ("    raise RuntimeError('cjin-conftest-boom')", "    raise RuntimeError('cjin-conftest-boom')"),
        ("E   RuntimeError: cjin-conftest-boom", "E   RuntimeError: cjin-conftest-boom"),
        ("CJIN_ENV not-json", "CJIN_ENV not-json"),
        ("CJIN_ENV [", "]"),
    ];
    assert_eq!(ending.len(), expected.len(), "stdout={stdout}\nstderr={stderr}");
    for (line, (starts, ends)) in ending.iter().zip(expected) {
        assert!(line.starts_with(starts) && line.ends_with(ends), "{line:?}\nstdout={stdout}\nstderr={stderr}");
    }
    assert_eq!(file_bytes(top, &[".git", ".ccting"]), before, "stdout={stdout}\nstderr={stderr}");
    assert_eq!(file_bytes(&ting.jin_state(), &["pycache"]), Default::default(), "stdout={stdout}\nstderr={stderr}");
}

#[cfg(unix)]
#[test]
fn init_ends_a_short_count_with_its_init_slower_path() {
    use std::os::unix::fs::PermissionsExt;

    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop.py", "def value():\n    return 1\n");
    write(top, "tests/a/test_a.py", "def test_a():\n    assert True\n");
    write(top, ".gitignore", ".ccting/\n");
    write(top, "incomplete-python", "#!/bin/sh\nprintf 'CJIN_COUNT 1\\n'\n");
    std::fs::set_permissions(top.join("incomplete-python"), std::fs::Permissions::from_mode(0o755)).unwrap();
    write(top, "jin.toml", &format!(
        "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"tests/a\"]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src\"]\n",
        serde_json::to_string(&top.join("incomplete-python").to_string_lossy()).unwrap()
    ));
    commit_all(top);
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "{indexed:?}");
    let out = init_command(top, &ting).output().unwrap();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "{out:?}");
    assert!(
        stderr.lines().rev().find(|line| !line.trim().is_empty())
            .is_some_and(|line| line == "cjin: tool fault: listing-incomplete; slower path: The same command once the runner lists its tests whole, or the declarations written by hand"),
        "{out:?}"
    );
}

#[cfg(unix)]
#[test]
fn init_keeps_a_failed_listing_with_its_reads_in_the_store() {
    use cjin_store::Inventories;

    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "src/shop.py", "def value():\n    return 1\n");
    write(top, "tests/a/test_a.py", "def test_a():\n    assert True\n");
    write(top, "tests/a/conftest.py", "raise RuntimeError('cjin-conftest-boom')\n");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    write(top, "jin.toml", &format!(
        "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"tests/a\"]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src\"]\n",
        serde_json::to_string(&crate::interpreter::interpreter()).unwrap()
    ));
    commit_all(top);
    let indexed = ting.call("init", top);
    assert!(indexed.status.success(), "{indexed:?}");
    let out = init_command(top, &ting).output().unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");

    let id = cjin_repo_git::open_repo(top).unwrap().id.unwrap();
    let name = cjin_store_db::repo_folder_name(&id, cfg!(windows));
    let store = cjin_store_db::open_store(&ting.jin_state(), name, &id, ccsrv_db::OpenMode::Write).unwrap();
    let inventories = store.inventories_of("py:tests/a").unwrap();
    assert_eq!(inventories.len(), 1);
    let inventory = &inventories[0];
    assert!(inventory.failure.as_deref().is_some_and(|failure| failure.contains("cjin-conftest-boom")));
    assert!(inventory.rows.iter().any(|row| row.name == "tests/a/conftest.py"), "{:?}", inventory.rows);
    assert_eq!(inventory.key, cjin_rows::registration_key(&inventory.rows));
}
