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
    let relative = format!("validation/tensile/demo/{id}.json");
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

macro_rules! m2_signed_checks_cases {
    ($( $name:ident: $signed:expr, $code:expr; )*) => {
        $(
            #[test]
            fn $name() {
                let repo = Scratch::repo();
                assert_eq!(repo.git(&["branch", "-M", "main"]).code, Some(0));
                let check = format!("{CHECK}{}", if $signed { "signed = true\n" } else { "" });
                repo.write("tensile.toml", &check);
                repo.write("src/a.txt", "one\n");
                repo.commit("fixture");
                let id = publish_receipt(&repo.0, &check, receipts::Verdict::Proven, &[]);
                let (code, out, err) = repo.run(&["checks"]);
                assert_eq!(code, $code, "{out} {err}");
                if $signed {
                    assert!(out.contains(&id) && out.contains("unsigned"), "{out} {err}");
                }
            }
        )*
    };
}

m2_signed_checks_cases! {
    m2_signed_checks_unsigned: true, 2;
    m2_signed_checks_unrestricted: false, 0;
}

fn checks(folder: &Path, json: bool) -> (u8, String, String) {
    let args = if json { vec!["checks".into(), "--json".into()] } else { vec!["checks".into()] };
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = crate::run_main(&args, &crate::seam::Wired, folder, None, 0, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

#[test]
fn malformed_file_reports_exact_place_problem_and_fix() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", BAD);
    repo.add("tensile.toml");
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 2);
    assert_eq!(out, "tensile.toml:1:1  the check has no run  add run = ...\nnext: add run = ...\n");
}

#[test]
fn duplicate_ids_in_two_tracked_files_name_both_places() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", SOUND);
    repo.write("nested/tensile.toml", SOUND);
    repo.add("tensile.toml");
    repo.add("nested/tensile.toml");
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 2);
    let line = out.lines().find(|line| line.contains("used twice")).unwrap();
    assert!(line.contains("nested/tensile.toml:2:6"), "{line}");
    assert!(line.starts_with("tensile.toml:2:6") || line.contains(" at tensile.toml:2:6"), "{line}");
    assert_eq!(out.lines().last(), Some("next: give each check its own id"));
}

#[test]
fn no_tracked_check_file_is_a_usage_error() {
    let repo = Scratch::repo();
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 2);
    assert!(out.lines().any(|line| line == "tn: no tensile.toml here"), "{out}");
}

#[test]
fn untracked_check_file_is_not_read() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", BAD);
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 2);
    assert!(out.lines().any(|line| line == "tn: no tensile.toml here"), "{out}");
    assert!(!out.contains("the check has no run"), "{out}");
}

#[test]
fn subfolder_finds_tracked_files_across_the_repository() {
    let repo = Scratch::repo();
    repo.write("elsewhere/tensile.toml", BAD);
    repo.add("elsewhere/tensile.toml");
    fs::create_dir(repo.0.join("working")).unwrap();
    let (code, out, _) = checks(&repo.0.join("working"), false);
    assert_eq!(code, 2);
    assert!(out.lines().any(|line| line == "elsewhere/tensile.toml:1:1  the check has no run  add run = ..."), "{out}");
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
    assert!(out.lines().any(|line| line == "tn: not a git repository"), "{out}");
}

#[test]
fn sound_check_reports_id_and_kind_without_claiming_proof() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", SOUND);
    repo.add("tensile.toml");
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
    repo.write("tensile.toml", &format!("{SOUND}tools = [\"tensile-no-such-tool-zit\"]\n"));
    repo.add("tensile.toml");
    let (code, out, _) = checks(&repo.0, false);
    assert_eq!(code, 3, "{out}");
    assert!(out.lines().any(|line| line.starts_with("demo") && line.contains("not available")), "{out}");
    assert_eq!(out.lines().last(), Some("next: install tensile-no-such-tool-zit"));
}

#[test]
fn sound_check_json_is_one_object_with_verb_and_exit() {
    let repo = Scratch::repo();
    repo.write("tensile.toml", SOUND);
    repo.add("tensile.toml");
    let (code, out, _) = checks(&repo.0, true);
    assert_eq!(code, 0, "{out}");
    assert_eq!(out.lines().count(), 1);
    assert!(out.starts_with('{') && out.ends_with("}\n"), "{out}");
    assert!(out.contains("\"verb\":\"checks\""), "{out}");
    assert!(out.contains("\"exit\":0"), "{out}");
}
