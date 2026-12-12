use std::fs;
use std::path::Path;

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};

const SOUND: &str = "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"git status\"\n";
const BAD: &str = "[[check]]\nid = \"demo\"\n";

#[test]
fn checks_rejects_tampered_receipt_and_accepts_restored_text() {
    let repo = Scratch::fixture();
    let id = publish_receipt(&repo.0, CHECK, receipts::Verdict::Proven, &[]);
    let relative = format!("validation/jin/demo/{id}.json");
    let path = repo.0.join(&relative);
    let original = fs::read_to_string(&path).unwrap();
    assert!(original.contains("\"proven\""));
    fs::write(&path, original.replacen("\"proven\"", "\"failed\"", 1)).unwrap();
    let (code, out, err) = checks(&repo.0, false);
    assert_eq!(code, 2, "{out} {err}");
    assert!(out.contains(&relative), "{out}");
    fs::write(&path, original).unwrap();
    let (code, out, err) = checks(&repo.0, false);
    assert_eq!(code, 0, "{out} {err}");
}

#[cfg(unix)]
#[test]
fn checks_reports_unreadable_receipts_and_prioritizes_non_receipts() {
    use std::os::unix::fs::PermissionsExt;

    for (tampered, expected_code) in [(false, 5), (true, 2)] {
        let repo = Scratch::fixture();
        let id = publish_receipt(&repo.0, CHECK, receipts::Verdict::Proven, &[]);
        let relative = format!("validation/jin/demo/{id}.json");
        let path = repo.0.join(&relative);
        let tampered_relative = if tampered {
            let other_check = CHECK.replace("\"demo\"", "\"other\"");
            let other_id = publish_receipt(&repo.0, &other_check, receipts::Verdict::Proven, &[]);
            let other_relative = format!("validation/jin/other/{other_id}.json");
            let other_path = repo.0.join(&other_relative);
            let original = fs::read_to_string(&other_path).unwrap();
            assert!(original.contains("\"proven\""));
            fs::write(&other_path, original.replacen("\"proven\"", "\"failed\"", 1)).unwrap();
            Some(other_relative)
        } else {
            None
        };
        let permissions = fs::metadata(&path).unwrap().permissions();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::read(&path).is_ok() {
            fs::set_permissions(&path, permissions).unwrap();
            eprintln!("skipped: process can read a mode-000 file (root)");
            return;
        }
        let outputs = [checks(&repo.0, false), checks(&repo.0, true)];
        fs::set_permissions(&path, permissions).unwrap();

        for (code, out, err) in outputs {
            assert_eq!(code, expected_code, "tampered={tampered}: {out} {err}");
            assert!(out.contains(&relative), "tampered={tampered}: {out} {err}");
            assert!(out.contains("cannot be read"), "tampered={tampered}: {out} {err}");
            if let Some(other_relative) = &tampered_relative {
                assert!(out.contains(other_relative), "{out} {err}");
            }
        }
    }
}

pub(crate) fn checks(folder: &Path, json: bool) -> (u8, String, String) {
    let args = if json { vec!["checks".into(), "--json".into()] } else { vec!["checks".into()] };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let moot = crate::moot::MootEnv::default();
    let code = crate::run_main_env(
        &args,
        &crate::seam::Wired,
        folder,
        None,
        None,
        None,
        None,
        0,
        &moot,
        &mut out,
        &mut err,
    );
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn malformed_file_reports_exact_place_problem_and_fix() {
    let repo = Scratch::repo();
    repo.write("jin.toml", BAD);
    repo.add("jin.toml");
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 2);
    assert_eq!(out, "jin.toml:1:1  the check has no run  add run = ...\nnext: add run = ...\n");
}

#[test]
fn duplicate_ids_in_two_tracked_files_name_both_places() {
    let repo = Scratch::repo();
    repo.write("jin.toml", SOUND);
    repo.write("nested/jin.toml", SOUND);
    repo.add("jin.toml");
    repo.add("nested/jin.toml");
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 2);
    let line = out.lines().find(|line| line.contains("used twice")).unwrap();
    assert!(line.contains("nested/jin.toml:2:6"), "{line}");
    assert!(line.starts_with("jin.toml:2:6") || line.contains(" at jin.toml:2:6"), "{line}");
    assert_eq!(out.lines().last(), Some("next: give each check its own id"));
}

#[test]
fn no_tracked_check_file_is_a_usage_error() {
    let repo = Scratch::repo();
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 2);
    assert!(out.lines().any(|line| line == "ccjin: no jin.toml here"), "{out}");
}

#[test]
fn untracked_check_file_is_not_read() {
    let cases: &[(&str, &[&str], &str, &str, &str)] = &[
        ("none", &[], "", "", ""),
        ("top", &["jin.toml"], "", "jin.toml", "jin.toml"),
        ("top from sub", &["jin.toml"], "sub", "jin.toml", "../jin.toml"),
        ("subfolder", &["sub/jin.toml", "other/jin.toml"], "sub", "sub/jin.toml", "jin.toml"),
        ("sibling only", &["other/jin.toml"], "sub", "", ""),
        ("several", &["sub/jin.toml", "jin.toml"], "", "jin.toml, sub/jin.toml", "jin.toml sub/jin.toml"),
    ];
    let mut failures = Vec::new();
    for &(name, files, cwd, display, add) in cases {
        for json in [false, true] {
            let result = std::panic::catch_unwind(|| {
                let repo = Scratch::repo();
                for file in files { repo.write(file, BAD); }
                fs::create_dir_all(repo.0.join(cwd)).unwrap();
                let (code, out, err) = checks(&repo.0.join(cwd), json);
                assert_eq!(code, 2, "{name} json={json}: {out} {err}");
                let next = if display.is_empty() {
                    "add a jin.toml, or run one command: ccjin run -- <command>".to_string()
                } else {
                    format!("git add {add}, then: ccjin checks")
                };
                let expected = if json {
                    let error = if display.is_empty() {
                        "\"error\":\"no jin.toml here\"".to_string()
                    } else {
                        let paths = display.split(", ").map(|path| format!("\"{path}\"")).collect::<Vec<_>>();
                        format!("\"error\":\"not tracked\",\"paths\":[{}]", paths.join(","))
                    };
                    format!("{{\"verb\":\"checks\",{error},\"exit\":2,\"next\":\"{next}\"}}\n")
                } else {
                    let what = if display.is_empty() {
                        "no jin.toml here".to_string()
                    } else if display.contains(", ") {
                        format!("{display} are not tracked, so ccjin does not read them")
                    } else {
                        format!("{display} is not tracked, so ccjin does not read it")
                    };
                    format!("ccjin: {what}\nnext: {next}\n")
                };
                assert_eq!(out, expected, "{name} json={json}");
                if name == "top from sub" && !json {
                    let command = out.lines().last().unwrap().strip_prefix("next: ").unwrap()
                        .split(", then:").next().unwrap();
                    let added = super::run_printed_step::run_printed_step(command, &repo.0.join(cwd));
                    assert_eq!(added.code, Some(0), "{added:?}");
                    assert_eq!(repo.git(&["ls-files", "jin.toml"]).stdout, b"jin.toml\n");
                }
            });
            if result.is_err() { failures.push((name, json)); }
        }
    }
    assert!(failures.is_empty(), "failed cases (name, json): {failures:?}");
}

#[test]
fn subfolder_finds_tracked_files_across_the_repository() {
    let repo = Scratch::repo();
    repo.write("elsewhere/jin.toml", BAD);
    repo.add("elsewhere/jin.toml");
    fs::create_dir(repo.0.join("working")).unwrap();
    let (code, out, _) = checks(&repo.0.join("working"), false);
    assert_eq!(code, 2);
    assert!(out.lines().any(|line| line == "elsewhere/jin.toml:1:1  the check has no run  add run = ..."), "{out}");
}

#[test]
fn outside_git_reports_not_a_repository() {
    let folder = Scratch::new();
    assert_ne!(
        folder.git(&["rev-parse", "--show-toplevel"]).code,
        Some(0),
        "the temp folder must be outside any git repository for this test"
    );
    let (code, out, _) = checks(&folder.0, false);
    assert_eq!(code, 2);
    assert!(out.lines().any(|line| line == "ccjin: not a git repository"), "{out}");
}

#[test]
fn sound_check_reports_id_and_kind_without_claiming_proof() {
    let repo = Scratch::repo();
    repo.write("jin.toml", SOUND);
    repo.add("jin.toml");
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 0, "{out}");
    let line = out.lines().find(|line| line.starts_with("demo")).unwrap();
    assert!(line.split_whitespace().nth(1) == Some("command"), "{line}");
    assert!(!line.contains("proven"), "{line}");
    assert!(out.lines().last().unwrap().starts_with("next: "), "{out}");
}

#[test]
fn missing_tool_exits_unavailable_and_suggests_install() {
    let repo = Scratch::repo();
    repo.write("jin.toml", &format!("{SOUND}tools = [\"jin-no-such-tool-zit\"]\n"));
    repo.add("jin.toml");
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 3, "{out}");
    assert!(out.lines().any(|line| line.starts_with("demo") && line.contains("not available")), "{out}");
    assert_eq!(out.lines().last(), Some("next: install jin-no-such-tool-zit"));
}

#[test]
fn sound_check_json_is_one_object_with_verb_and_exit() {
    let repo = Scratch::repo();
    repo.write("jin.toml", SOUND);
    repo.add("jin.toml");
    let (code, out, _) = checks(&repo.0, true);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with('{') && out.ends_with("}\n"), "{out}");
    assert!(out.contains("\"verb\":\"checks\""), "{out}");
    assert!(out.contains("\"exit\":0"), "{out}");
}
