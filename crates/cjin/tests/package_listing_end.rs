// codechi:test rit
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use scratch_ting::ScratchTing;
use std::{fs, os::unix::fs::PermissionsExt, process::Command};

const SLOW_METADATA: &str = r#"#!/bin/sh
case " $* " in
*" metadata --no-deps "*)
  sleep 2
  while [ "$#" -gt 0 ]; do [ "$1" = "--manifest-path" ] && manifest=$2; shift; done
  folder=${manifest%/Cargo.toml}
  printf '{"workspace_root":"%s","packages":[{"name":"%s","manifest_path":"%s","dependencies":[]}]}\n' "$folder" "${folder##*/}" "$manifest"
  ;;
*) echo "fake cargo: $*" >&2; exit 1 ;;
esac
"#;

#[test]
fn every_metadata_call_of_a_listing_shares_its_one_end() {
    let rows: [(&str, &[&str], &[&str]); 2] = [
        ("prove: package roots of two workspaces", &["prove", "--level", "zut", "--plan"], &["a", "b"]),
        ("init: package roots then packages of one root", &["init"], &["a"]),
    ];
    let mut failed = Vec::new();
    for (row, args, roots) in rows {
        let dir = tempfile::tempdir().unwrap();
        let top = dir.path();
        let ting = ScratchTing::new();
        for root in ["a", "b"] {
            fs::create_dir(top.join(root)).unwrap();
            fs::write(top.join(root).join("Cargo.toml"), format!("[package]\nname = \"{root}\"\nversion = \"0.1.0\"\n")).unwrap();
        }
        fs::write(top.join("jin.toml"), format!(
            "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"rs\"\nkind = \"cargo\"\nroots = {}\n[limits]\nbuild = \"3s\"\n",
            serde_json::to_string(roots).unwrap()
        )).unwrap();
        for git in [&["init", "-q", "-b", "main"][..], &["add", "-A"], &["commit", "-qm", "one"]] {
            assert!(Command::new("git").current_dir(top).args(["-c", "user.name=t", "-c", "user.email=t@t"])
                .args(git).status().unwrap().success(), "{row}: git {git:?}");
        }
        let tools = tempfile::tempdir().unwrap();
        let cargo = tools.path().join("cargo");
        fs::write(&cargo, SLOW_METADATA).unwrap();
        fs::set_permissions(&cargo, fs::Permissions::from_mode(0o755)).unwrap();
        let out = ting.cjin().current_dir(top).env("CARGO", &cargo).args(args).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr);
        let ended = out.status.code() == Some(4)
            && stderr.lines().last().is_some_and(|line| line.contains("tool fault: listing-timeout;"))
            && stderr.contains("metadata --no-deps")
            && stderr.contains("was stopped at the 3 s deadline");
        if !ended {
            failed.push(format!("{row}: exit {:?}: {stderr}", out.status.code()));
        }
    }
    assert!(failed.is_empty(), "{}", failed.join("\n\n"));
}
