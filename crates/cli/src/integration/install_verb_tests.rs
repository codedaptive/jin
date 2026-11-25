use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use super::scratch_repo::Scratch;
use crate::args::{InstallArgs, UninstallArgs};
use crate::install::{install_answer, uninstall_answer, InstallHost};
use crate::verbs::Answer;

const EXE: &[u8] = b"fake tensile executable\n";

struct Fixture {
    root: Scratch,
    host: InstallHost,
}

impl Fixture {
    fn new() -> Self {
        let root = Scratch::new();
        let home = root.0.join("home");
        let cwd = root.0.join("cwd");
        let exe = root.0.join("source/tensile");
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
            &InstallArgs { no_place: false, short_name: false, targets: None, local: false, yes: true, json },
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
        ".local", ".local/bin", ".local/bin/tensile", ".local/bin/tn",
        ".local/state", ".local/state/tensile", ".local/state/tensile/installed",
        ".claude/skills", ".claude/skills/tensile", ".claude/skills/tensile/SKILL.md",
    ];
    assert_eq!(added.len(), expected.len(), "{added:?}");
    for path in expected {
        assert!(added.contains(Path::new(path)), "missing {path}");
    }
    for path in [".local", ".local/bin", ".local/state", ".local/state/tensile", ".claude/skills", ".claude/skills/tensile"] {
        assert_eq!(after.get(Path::new(path)), Some(&Entry::Dir));
    }
    assert_eq!(after.get(Path::new(".local/bin/tensile")), Some(&Entry::File(EXE.to_vec())));
    assert_eq!(after.get(Path::new(".local/bin/tn")), Some(&Entry::Link(f.host.home.join(".local/bin/tensile"))));
    for path in [".local/state/tensile/installed", ".claude/skills/tensile/SKILL.md"] {
        assert!(matches!(after.get(Path::new(path)), Some(Entry::File(_))), "{path}");
    }
    success(&f.install(false));
    assert_eq!(snapshot(&f.host.home), after);
}

#[test]
fn install_verb_uninstall_restores_tree_and_keeps_evidence() {
    let f = Fixture::new();
    fs::create_dir(f.host.home.join(".claude")).unwrap();
    let receipt = "repo/validation/tensile/demo/0123456789abcdef.json";
    let savings = ".local/state/tensile/savings.jsonl";
    f.root.write("home/repo/validation/tensile/demo/0123456789abcdef.json", "receipt bytes\n");
    f.root.write("home/.local/state/tensile/savings.jsonl", "savings bytes\n");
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
fn install_verb_keeps_foreign_tn_on_path() {
    let mut f = Fixture::new();
    let foreign = f.root.0.join("foreign/tn");
    executable(&foreign, b"#!/bin/sh\nexit 0\n");
    let perms = fs::metadata(&foreign).unwrap().permissions();
    f.host.path_var = Some(std::env::join_paths([foreign.parent().unwrap(), &f.host.home.join(".local/bin")]).unwrap());
    success(&f.install(false));
    assert!(fs::symlink_metadata(f.host.home.join(".local/bin/tn")).is_err());
    assert_eq!(fs::read(&foreign).unwrap(), b"#!/bin/sh\nexit 0\n");
    assert_eq!(fs::metadata(&foreign).unwrap().permissions(), perms);
    success(&f.uninstall(false));
    assert_eq!(fs::read(&foreign).unwrap(), b"#!/bin/sh\nexit 0\n");
    assert_eq!(fs::metadata(&foreign).unwrap().permissions(), perms);
}

#[test]
fn install_verb_keeps_foreign_tn_in_bin() {
    let f = Fixture::new();
    let foreign = f.host.home.join(".local/bin/tn");
    executable(&foreign, b"foreign tn\n");
    success(&f.install(false));
    assert_eq!(fs::read(&foreign).unwrap(), b"foreign tn\n");
    success(&f.uninstall(false));
    assert_eq!(fs::read(&foreign).unwrap(), b"foreign tn\n");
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
