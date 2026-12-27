// codechi:test rit
use crate::prove::prove;
use crate::scratch_ting::ScratchTing;
use crate::write::write;
use std::process::Command;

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
    let indexed = ting.call("init", top);
    let (bounded, first) = prove(top, &ting, &["--within", "150s"]);
    write(top, "z/test_a.py", &format!("# codechi:test zut\n{six}\n"));
    let synced = ting.call("sync", top);
    let (_, known) = prove(top, &ting, &["--within", "150s", "--jobs", "2"]);
    assert!(indexed.status.success(), "{indexed:?}");
    assert_eq!((first["exit"].as_i64(), first["ran"].as_i64()), (Some(0), Some(7)),
        "a first bounded proof with no stored durations did not run its tests: {first}");
    let stderr = String::from_utf8_lossy(&bounded.stderr);
    assert!(stderr.lines().any(|line| line.starts_with("size: this proof runs 7 tests, how long they take is not yet known")), "{bounded:?}");
    assert!(stderr.lines().any(|line| line.starts_with("no upstream and no develop: taken against HEAD")), "{bounded:?}");
    assert!(synced.status.success(), "{synced:?}");
    assert_eq!((known["exit"].as_i64(), known["ran"].as_i64()), (Some(0), Some(6)), "{known}");
}
