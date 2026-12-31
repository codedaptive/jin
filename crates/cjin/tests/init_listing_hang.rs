// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::time::{Duration, Instant};
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

#[test]
fn a_hung_listing_of_a_pytest_root_with_five_files_ends_init_at_one_deadline() {
    let dir = tempfile::tempdir().unwrap();
    let tools = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    let python = tools.path().join("python3");
    fs::write(&python, "#!/bin/sh\nexec sleep 600\n").unwrap();
    fs::set_permissions(&python, fs::Permissions::from_mode(0o755)).unwrap();
    fs::write(top.join("jin.toml"), format!(
        "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n\n\
         [[zone]]\nname = \"z\"\npaths = [\"z\"]\n\n[limits]\nbuild = \"3s\"\n",
        serde_json::to_string(python.to_str().unwrap()).unwrap()
    )).unwrap();
    fs::write(top.join(".gitignore"), ".ccting/\n__pycache__/\n").unwrap();
    fs::create_dir(top.join("z")).unwrap();
    fs::write(top.join("z/__init__.py"), "").unwrap();
    for name in ["a", "b", "c", "d", "e"] {
        fs::write(top.join(format!("z/test_{name}.py")), format!("# codechi:test zut\n\ndef test_{name}():\n    assert True\n")).unwrap();
    }
    for args in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["commit", "-qm", "one"]] {
        assert!(Command::new("git").current_dir(top).args(["-c", "user.name=t", "-c", "user.email=t@t"])
            .args(args).status().unwrap().success(), "git {args:?}");
    }
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let started = Instant::now();
    let out = ting.cjin().current_dir(top).arg("init").output().unwrap();
    let took = started.elapsed();
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(4), "{stderr}");
    assert!(stderr.lines().last().is_some_and(|line| line.contains("tool fault: listing-timeout;")), "{stderr}");
    assert!(stderr.contains("was stopped at the 3 s deadline"), "{stderr}");
    assert!(took < Duration::from_secs(10), "init took {took:?} for one root with a 3 s listing deadline: {stderr}");
}
