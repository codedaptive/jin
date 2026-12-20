// codechi:test validation
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/within_steps.rs"]
mod within_steps;
#[path = "support/write_file.rs"]
mod write_file;

use scratch_ting::ScratchTing;
use std::process::Command;
use within_steps::prove;
use write_file::write;

#[test]
fn r72_the_first_file_is_launched_whatever_it_needs_and_a_later_one_is_held_back() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "jin.toml", "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nroots = [\"z\"]\n\n\
        [[zone]]\nname = \"z\"\npaths = [\"z\"]\n");
    write(top, "z/__init__.py", "");
    write(top, ".gitignore", ".ccting/\n__pycache__/\n");
    let slow = |n: usize| format!("# codechi:test zut\nimport time\n{}\n\ndef test_slow():\n    time.sleep(3)\n", "#\n".repeat(n));
    write(top, "z/test_a.py", &slow(0));
    write(top, "z/test_b.py", &slow(0));
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["-c", "user.name=t", "-c", "user.email=t@t", "commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(args).status().unwrap().success());
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    let (_, full) = prove(top, &ting, &["--full", "--because", "stored durations"]);
    write(top, "z/test_a.py", &slow(1));
    write(top, "z/test_b.py", &slow(1));
    let synced = ting.ting().arg("sync").arg(top).output().unwrap();
    let (_, bounded) = prove(top, &ting, &["--within", "2s"]);
    assert!(indexed.status.success() && synced.status.success(), "{indexed:?} {synced:?}");
    assert_eq!(full["ran"].as_i64(), Some(2), "{full}");
    let findings = bounded["refusal"].to_string();
    assert_eq!((bounded["exit"].as_i64(), bounded["ran"].as_i64()), (Some(4), Some(0)), "ruling 88: the bound stops the first: {bounded}");
    assert!(findings.contains("1 test runs were started, but the bound stopped 1 tests"),
        "the first file was not launched, the second was not held back, or the call did not say why it made no progress: {bounded}");
}
