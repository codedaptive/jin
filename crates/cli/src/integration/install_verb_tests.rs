use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use super::scratch_repo::Scratch;
use crate::args::{InstallArgs, UninstallArgs};
use crate::install::{install_answer, uninstall_answer, Harness, InstallHost};
use crate::verbs::Answer;

const EXE: &[u8] = b"fake ccjin executable\n";

struct Fixture {
    root: Scratch,
    host: InstallHost,
}

impl Fixture {
    fn new() -> Self {
        let root = Scratch::new();
        let home = root.0.join("home");
        let cwd = root.0.join("cwd");
        let exe = root.0.join("source/ccjin");
        fs::create_dir(&home).unwrap();
        fs::create_dir(&cwd).unwrap();
        executable(&exe, EXE);
        let host = InstallHost {
            path_var: Some(home.join(".local/bin").into_os_string()),
            home,
            exe,
            cwd,
            prefixes: vec![],
            interactive: false,
        };
        Self { root, host }
    }

    fn install(&self, json: bool) -> Answer {
        install_answer(
            &InstallArgs { no_place: false, targets: None, local: false, yes: true, json },
            &self.host,
            &mut |_| panic!("unexpected picker"),
        )
    }

    fn uninstall(&self, json: bool) -> Answer {
        uninstall_answer(&UninstallArgs { json }, &self.host)
    }
}

fn executable(path: &Path, contents: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, contents).unwrap();
    // Windows has no exec bit to set.
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Entry {
    Dir,
    File(Vec<u8>),
    Link(PathBuf),
}

fn snapshot(root: &Path) -> BTreeMap<PathBuf, Entry> {
    fn visit(root: &Path, dir: &Path, entries: &mut BTreeMap<PathBuf, Entry>) {
        for item in fs::read_dir(dir).unwrap() {
            let path = item.unwrap().path();
            let kind = fs::symlink_metadata(&path).unwrap().file_type();
            let entry = if kind.is_symlink() {
                Entry::Link(fs::read_link(&path).unwrap())
            } else if kind.is_dir() {
                visit(root, &path, entries);
                Entry::Dir
            } else {
                Entry::File(fs::read(&path).unwrap())
            };
            entries.insert(path.strip_prefix(root).unwrap().to_path_buf(), entry);
        }
    }
    let mut entries = BTreeMap::new();
    visit(root, root, &mut entries);
    entries
}

fn success(answer: &Answer) {
    assert_eq!(answer.code, 0, "{}", answer.stdout);
    assert!(answer.stdout.lines().last().unwrap().starts_with("next: "), "{}", answer.stdout);
}

macro_rules! install_target_cases {
    ($( $name:ident: $targets:expr, $claude:expr, $codex:expr, $grok:expr; )*) => { $(
        #[test]
        fn $name() {
            let f = Fixture::new();
            for folder in [".claude", ".codex", ".grok", ".cursor"] {
                fs::create_dir(f.host.home.join(folder)).unwrap();
            }
            let args = InstallArgs { no_place: false, targets: $targets, local: false, yes: true, json: false };
            success(&install_answer(&args, &f.host, &mut |_| panic!("unexpected picker")));
            for (folder, expected) in [
                (".claude", $claude), (".codex", $codex), (".grok", $grok), (".cursor", false),
            ] {
                assert_eq!(f.host.home.join(folder).join("skills/ccjin/SKILL.md").is_file(), expected, "{folder}");
                if !expected {
                    assert!(!f.host.home.join(folder).join("skills").exists(), "{folder}");
                }
            }
        }
    )* };
}

install_target_cases! {
    install_verb_target_claude: Some(vec![Harness::Claude]), true, false, false;
    install_verb_target_codex: Some(vec![Harness::Codex]), false, true, false;
    install_verb_target_grok: Some(vec![Harness::Grok]), false, false, true;
    install_verb_yes_detects_grok: None, true, true, true;
}

#[test]
fn uninstall_verb_removes_legacy_cursor_skill() {
    let f = Fixture::new();
    let skill = f.host.home.join(".cursor/skills/ccjin/SKILL.md");
    f.root.write("home/.cursor/skills/ccjin/SKILL.md", "old skill\n");
    f.root.write("home/.local/state/ccjin/installed", &format!("file {}\n", skill.display()));
    success(&f.uninstall(false));
    assert!(!skill.exists());
}

#[test]
fn install_verb_places_exact_tree_and_is_repeatable() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let before = snapshot(&f.host.home);
    success(&f.install(false));
    let after = snapshot(&f.host.home);
    for (path, entry) in &before {
        assert_eq!(after.get(path), Some(entry), "{}", path.display());
    }
    let added: BTreeSet<PathBuf> = after.keys().filter(|path| !before.contains_key(*path)).cloned().collect();
    let expected = [
        ".local", ".local/bin", ".local/bin/ccjin",
        ".local/state", ".local/state/ccjin", ".local/state/ccjin/installed",
        ".claude/skills", ".claude/skills/ccjin", ".claude/skills/ccjin/SKILL.md",
    ];
    assert_eq!(added.len(), expected.len(), "{added:?}");
    for path in expected {
        assert!(added.contains(Path::new(path)), "missing {path}");
    }
    for path in [".local", ".local/bin", ".local/state", ".local/state/ccjin", ".claude/skills", ".claude/skills/ccjin"] {
        assert_eq!(after.get(Path::new(path)), Some(&Entry::Dir));
    }
    assert_eq!(after.get(Path::new(".local/bin/ccjin")), Some(&Entry::File(EXE.to_vec())));
    for path in [".local/state/ccjin/installed", ".claude/skills/ccjin/SKILL.md"] {
        assert!(matches!(after.get(Path::new(path)), Some(Entry::File(_))), "{path}");
    }
    success(&f.install(false));
    assert_eq!(snapshot(&f.host.home), after);
}

#[test]
fn install_verb_uninstall_restores_tree_and_keeps_evidence() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let receipt = "repo/validation/jin/demo/0123456789abcdef.json";
    let savings = ".local/state/ccjin/savings.jsonl";
    f.root.write("home/repo/validation/jin/demo/0123456789abcdef.json", "receipt bytes\n");
    f.root.write("home/.local/state/ccjin/savings.jsonl", "savings bytes\n");
    let before = snapshot(&f.host.home);
    success(&f.install(false));
    assert_eq!(fs::read(f.host.home.join(receipt)).unwrap(), b"receipt bytes\n");
    assert_eq!(fs::read(f.host.home.join(savings)).unwrap(), b"savings bytes\n");
    success(&f.uninstall(false));
    assert_eq!(snapshot(&f.host.home), before);
    assert_eq!(fs::read(f.host.home.join(receipt)).unwrap(), b"receipt bytes\n");
    assert_eq!(fs::read(f.host.home.join(savings)).unwrap(), b"savings bytes\n");
    let answer = f.uninstall(false);
    success(&answer);
    assert!(answer.stdout.contains("nothing to remove"), "{}", answer.stdout);
    assert_eq!(snapshot(&f.host.home), before);
}

#[test]
fn install_verb_keeps_foreign_ccjin_in_bin() {
    let f = Fixture::new();
    let foreign = f.host.home.join(".local/bin/ccjin");
    executable(&foreign, b"foreign ccjin\n");
    let answer = f.install(false);
    success(&answer);
    // The binary path as install names it, on every platform: HOME joined with `.local`, `bin` and `ccjin`.
    let binary = f.host.home.join(".local").join("bin").join("ccjin");
    let kept = format!("kept {}: it was not placed by ccjin install", binary.display());
    assert!(answer.stdout.contains(&kept), "{}", answer.stdout);
    assert_eq!(fs::read(&foreign).unwrap(), b"foreign ccjin\n");
    success(&f.uninstall(false));
    assert_eq!(fs::read(&foreign).unwrap(), b"foreign ccjin\n");
}

#[cfg(unix)]
#[test]
fn install_verb_keeps_link_to_this_ccjin_and_wires_skill() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let binary = f.host.home.join(".local").join("bin").join("ccjin");
    fs::create_dir_all(binary.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&f.host.exe, &binary).unwrap();

    let answer = f.install(false);
    success(&answer);
    assert!(answer.stdout.contains(&format!("kept {}: it links to this ccjin", binary.display())), "{}", answer.stdout);
    assert!(!answer.stdout.contains("move it away"), "{}", answer.stdout);
    assert!(fs::symlink_metadata(&binary).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_link(&binary).unwrap(), f.host.exe);
    assert!(answer.stdout.contains("wired skill"), "{}", answer.stdout);
}

#[cfg(unix)]
#[test]
fn install_verb_replaces_a_recorded_binary_changed_to_a_link() {
    let f = Fixture::new();
    let binary = f.host.home.join(".local/bin/ccjin");
    success(&f.install(false));
    fs::remove_file(&binary).unwrap();
    std::os::unix::fs::symlink(&f.host.exe, &binary).unwrap();

    let answer = f.install(false);
    success(&answer);
    assert!(answer.stdout.lines().any(|line| line == format!("placed {}", binary.display())), "{}", answer.stdout);
    assert!(!answer.stdout.contains(&format!("kept {}: it links to this ccjin", binary.display())), "{}", answer.stdout);
    assert!(!fs::symlink_metadata(&binary).unwrap().file_type().is_symlink());
}

#[test]
fn install_verb_json_is_one_object_for_each_verb() {
    let f = Fixture::new();
    for answer in [f.install(true), f.uninstall(true)] {
        assert_eq!(answer.code, 0, "{}", answer.stdout);
        assert_eq!(answer.stdout.lines().count(), 1, "{}", answer.stdout);
        assert!(answer.stdout.starts_with('{'), "{}", answer.stdout);
        assert!(answer.stdout.ends_with("}\n"), "{}", answer.stdout);
        assert!(answer.stdout.contains("\"exit\":0"), "{}", answer.stdout);
        assert!(answer.stdout.contains("\"next\":"), "{}", answer.stdout);
    }
}
