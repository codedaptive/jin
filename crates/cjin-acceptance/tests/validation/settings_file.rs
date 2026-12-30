// codechi:test validation

use super::{fixture::{checked, Repo}, report, Python};
use std::fs;

const LEGACY: &str = "jin.toml";
const CODE_CHI: &str = ".code-chi/jin.toml";
const ORIGINAL: &str = "# keep this comment\nlevels = [ \"zut\",  \"zit\", \"rit\" ]  # keep spacing\n\n[[runner]]\nname = 'py'\nkind = 'pytest'\nroots = [ 'suite' ]\n";

fn init_fixture() -> Repo {
    let repo = Python.repo();
    repo.write("suite/__init__.py", "");
    Python.add(&repo, "one", "", "pass");
    repo
}

fn init_location(existing: Option<&str>) {
    let repo = init_fixture();
    fs::remove_file(repo.root.join(LEGACY)).unwrap();
    if let Some(path) = existing {
        repo.write(path, ORIGINAL);
    }
    repo.commit();
    repo.index();
    let output = checked(repo.cjin(&["init"]).output().unwrap(), 0);
    let chosen = existing.unwrap_or(CODE_CHI);
    let other = if chosen == LEGACY { CODE_CHI } else { LEGACY };
    let text = fs::read_to_string(repo.root.join(chosen)).unwrap();
    assert!(!repo.root.join(other).exists(), "{output}");
    if existing.is_some() {
        assert!(text.contains(ORIGINAL), "{text}\n{output}");
    } else {
        assert!(repo.root.join(".code-chi").is_dir(), "{output}");
        assert!(text.contains("levels"), "{text}\n{output}");
    }
    assert!(text.contains("[[runner]]"), "{text}\n{output}");
    assert!(text.contains("[[zone]]"), "{text}\n{output}");
}

macro_rules! init_rows {
    ($($name:ident: $path:expr),+ $(,)?) => {$ (
        #[test]
        fn $name() { init_location($path); }
    )+};
}

init_rows! {
    init_neither: None,
    init_legacy: Some(LEGACY),
    init_code_chi: Some(CODE_CHI),
}

fn undeclared_is_read_only(path: &str) {
    let repo = init_fixture();
    fs::remove_file(repo.root.join(LEGACY)).unwrap();
    repo.write(path, ORIGINAL);
    repo.commit();
    repo.index();
    checked(repo.cjin(&["init", "--undeclared"]).output().unwrap(), 0);
    assert_eq!(fs::read_to_string(repo.root.join(path)).unwrap(), ORIGINAL);
    let other = if path == LEGACY { CODE_CHI } else { LEGACY };
    assert!(!repo.root.join(other).exists());
}

#[test]
fn undeclared_legacy_is_read_only() { undeclared_is_read_only(LEGACY); }

#[test]
fn undeclared_code_chi_is_read_only() { undeclared_is_read_only(CODE_CHI); }

#[test]
fn init_both_refuses_without_changing_either() {
    let repo = init_fixture();
    repo.write(LEGACY, ORIGINAL);
    repo.write(CODE_CHI, ORIGINAL);
    repo.commit();
    repo.index();
    let output = checked(repo.cjin(&["init"]).output().unwrap(), 4);
    assert!(output.contains("bad-config") && output.contains(CODE_CHI) && output.replace(CODE_CHI, "").contains(LEGACY), "{output}");
    assert_eq!(fs::read_to_string(repo.root.join(LEGACY)).unwrap(), ORIGINAL);
    assert_eq!(fs::read_to_string(repo.root.join(CODE_CHI)).unwrap(), ORIGINAL);
}

#[cfg(unix)]
fn unreadable_location(parent: bool) {
    use std::os::unix::fs::symlink;
    let repo = init_fixture();
    fs::remove_file(repo.root.join(LEGACY)).unwrap();
    repo.commit();
    repo.index();
    if parent {
        symlink(".code-chi", repo.root.join(".code-chi")).unwrap();
    } else {
        fs::create_dir(repo.root.join(".code-chi")).unwrap();
        symlink("jin.toml", repo.root.join(CODE_CHI)).unwrap();
    }
    let output = checked(repo.cjin(&["init"]).output().unwrap(), 4);
    assert!(output.contains("bad-config") && output.contains(CODE_CHI), "{output}");
    let link = if parent { ".code-chi" } else { CODE_CHI };
    assert_eq!(fs::read_link(repo.root.join(link)).unwrap(), std::path::Path::new(if parent { ".code-chi" } else { "jin.toml" }));
    assert!(!repo.root.join(LEGACY).exists());
}

#[cfg(unix)]
#[test]
fn init_unreadable_settings_is_bad_config() { unreadable_location(false); }

#[cfg(unix)]
#[test]
fn init_unreadable_parent_is_bad_config() { unreadable_location(true); }

#[cfg(unix)]
fn permission_denied(parent: bool) {
    use std::os::unix::fs::PermissionsExt;
    let repo = init_fixture();
    fs::remove_file(repo.root.join(LEGACY)).unwrap();
    repo.write(CODE_CHI, ORIGINAL);
    repo.commit();
    repo.index();
    let settings = repo.root.join(CODE_CHI);
    let restricted = if parent { repo.root.join(".code-chi") } else { settings.clone() };
    let mode = fs::metadata(&restricted).unwrap().permissions().mode();
    fs::set_permissions(&restricted, fs::Permissions::from_mode(0)).unwrap();
    if fs::File::open(&settings).is_ok() {
        fs::set_permissions(&restricted, fs::Permissions::from_mode(mode)).unwrap();
        return;
    }
    let output = repo.cjin(&["init"]).output().unwrap();
    fs::set_permissions(&restricted, fs::Permissions::from_mode(mode)).unwrap();
    let text = checked(output, 4);
    assert!(text.contains("bad-config") && text.contains(CODE_CHI), "{text}");
    assert_eq!(fs::read_to_string(&settings).unwrap(), ORIGINAL);
    assert!(!repo.root.join(LEGACY).exists());
}

#[cfg(unix)]
#[test]
fn init_permission_denied_settings_is_bad_config() { permission_denied(false); }

#[cfg(unix)]
#[test]
fn init_permission_denied_parent_is_bad_config() { permission_denied(true); }

#[test]
fn non_directory_parent_is_absent_for_readers() {
    let repo = init_fixture();
    repo.write(LEGACY, ORIGINAL);
    repo.commit();
    repo.index();
    repo.write(".code-chi", "not a directory");
    let output = checked(repo.cjin(&["prove", "--plan"]).output().unwrap(), 0);
    assert!(!output.contains("bad-config"), "{output}");
    assert_eq!(fs::read_to_string(repo.root.join(".code-chi")).unwrap(), "not a directory");
    assert_eq!(fs::read_to_string(repo.root.join(LEGACY)).unwrap(), ORIGINAL);
}

fn override_location(relative: bool) {
    let repo = init_fixture();
    let valid = fs::read_to_string(repo.root.join(LEGACY)).unwrap();
    repo.write("nested/selected.toml", &valid);
    repo.write(LEGACY, "not valid = [");
    repo.write(CODE_CHI, "also not valid = [");
    repo.commit();
    repo.index();
    let selected = repo.root.join("nested/selected.toml");
    let value = if relative { std::path::Path::new("selected.toml") } else { selected.as_path() };
    let output = checked(repo.cjin(&["init"]).current_dir(repo.root.join("nested")).env("CJIN_CONFIG", value).output().unwrap(), 0);
    let augmented = fs::read_to_string(&selected).unwrap();
    assert!(augmented.contains(&valid) && augmented.contains("[[zone]]"), "{augmented}\n{output}");
    assert_eq!(fs::read_to_string(repo.root.join(LEGACY)).unwrap(), "not valid = [");
    assert_eq!(fs::read_to_string(repo.root.join(CODE_CHI)).unwrap(), "also not valid = [");
    let out = repo.cjin(&["prove", "--full", "--because", "override", "--json"])
        .current_dir(repo.root.join("nested")).env("CJIN_CONFIG", value).output().unwrap();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    report::counts(&result, 1);
    assert_eq!(report::test(&result, &Python.id("one"))["outcome"], "pass", "{result}");
}

#[test]
fn relative_override_bypasses_defaults_and_uses_top_relative_paths() { override_location(true); }

#[test]
fn absolute_override_bypasses_defaults_and_uses_top_relative_paths() { override_location(false); }

#[test]
fn moved_identical_settings_reuse_the_result() {
    let repo = init_fixture();
    let first = repo.record(1);
    let id = Python.id("one");
    let saved = report::test(&first, &id)["result_id"].clone();
    assert!(!saved.is_null(), "{first}");
    fs::create_dir(repo.root.join(".code-chi")).unwrap();
    fs::rename(repo.root.join(LEGACY), repo.root.join(CODE_CHI)).unwrap();
    let second = repo.full(0);
    report::counts(&second, 0);
    let row = report::test(&second, &id);
    assert_eq!(row["answered"], true, "{second}");
    assert_eq!(row["result_id"], saved, "{second}");
}
