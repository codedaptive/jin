// codechi:test rit
use crate::scratch_ting::ScratchTing;
use crate::write::write;
use std::path::Path;
use std::process::{Command, Output};

fn prove(top: &Path, ting: &ScratchTing, args: &[&str]) -> (Output, serde_json::Value) {
    let out = ting.cjin().current_dir(top)
        .args(["prove", "--level", "zut", "--json"]).args(args).output().unwrap();
    let value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    (out, value)
}

#[test]
fn r61_a_first_bounded_proof_with_no_stored_durations_runs_its_tests() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let six: String = (0..6).map(|n| format!("\n\ndef test_{n}():\n    assert True\n")).collect();
    write(top, "z/test_a.py", &format!("# codechi:test zut\n{six}"));
    write(top, "z/test_b.py", "# codechi:test zut\n\n\ndef test_b():\n    assert True\n");
    assert!(Command::new("git").current_dir(top).args(["add", "-A"]).status().unwrap().success());
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let (bounded, first) = prove(top, &ting, &["--within", "150s"]);
    write(top, "z/test_a.py", &format!("# codechi:test zut\n{six}\n"));
    let synced = ting.ting().arg("sync").arg(top).output().unwrap();
    let (_, known) = prove(top, &ting, &["--within", "150s", "--jobs", "2"]);
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!((first["exit"].as_i64(), first["ran"].as_i64()), (Some(0), Some(7)),
        "a first bounded proof with no stored durations did not run its tests: {first}");
    assert!(String::from_utf8_lossy(&bounded.stderr).contains("cjin: size: this proof runs 7 tests, how long they take is not yet known"), "{bounded:?}");
    assert!(synced.status.success(), "{synced:?}");
    assert_eq!((known["exit"].as_i64(), known["ran"].as_i64()), (Some(0), Some(6)), "{known}");
}

#[test]
fn r72_the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    let slow = |seconds: u32| format!("# codechi:test zut\nimport time\n\n\ndef test_slow():\n    time.sleep({seconds})\n");
    write(top, "z/test_a.py", &slow(21));
    write(top, "z/test_b.py", &slow(21));
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let (_, full) = prove(top, &ting, &["--full", "--because", "stored durations", "--jobs", "2"]);
    write(top, "z/test_a.py", &slow(120));
    write(top, "z/test_b.py", &slow(120));
    let synced = ting.ting().arg("sync").arg(top).output().unwrap();
    let (_, bounded) = prove(top, &ting, &["--within", "20s"]);
    assert!(indexed.status.success() && synced.status.success(), "{indexed:?} {synced:?}");
    assert_eq!(full["ran"].as_i64(), Some(2), "{full}");
    let findings = bounded["refusal"].to_string();
    assert_eq!((bounded["exit"].as_i64(), bounded["ran"].as_i64()), (Some(4), Some(0)), "ruling 88: the bound stops the first: {bounded}");
    assert!(findings.contains("1 test runs were started, but the bound stopped 1 tests"),
        "the first file was not launched, the second was not held back, or the call did not say why it made no progress: {bounded}");
}
