use super::support::{check, git, TempDir};
use checks::{Cover, Kind};
use receipts::Verdict;
use runners::cover::{read_covered_code, read_folder};
use runners::{command_inputs, InputState, RunOptions};
use std::fs;

fn fixture() -> TempDir {
    let dir = TempDir::new();
    for folder in ["src", "tools", "build", "sub", "validation/jin", ".jin"] {
        fs::create_dir_all(dir.path(folder)).unwrap();
    }
    for (path, content) in [
        ("src/main.rs", "source"),
        ("install.sh", "exit 0\n"),
        ("tools/gen.py", "generator"),
        ("jin.toml", ""),
        ("sub/jin.toml", ""),
        ("sub/local.sh", "exit 0\n"),
        (".gitignore", "ign.sh\nbuild/\n"),
        ("ign.sh", "ignored"),
        ("build/out.txt", "output"),
        ("validation/jin/receipt", "receipt"),
        (".jin/cache", "cache"),
    ] {
        fs::write(dir.path(path), content).unwrap();
    }
    fs::write(dir.outside("declared"), "declared").unwrap();
    fs::write(dir.outside("o.sh"), "outside").unwrap();
    fs::create_dir(dir.outside("ofold")).unwrap();
    fs::write(dir.outside("ofold/file"), "outside folder").unwrap();
    git(&dir, &["add", "."]);
    git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "initial"]);
    dir
}

#[test]
fn command_inputs_sorts_each_word_kind() {
    let dir = fixture();
    let outside_file = dir.outside("o.sh").to_str().unwrap().to_owned();
    let outside_folder = dir.outside("ofold").to_str().unwrap().to_owned();
    let rows = [
        (
            "kinds",
            "jin.toml",
            vec!["sh", "install.sh", "tools", "ign.sh", "build", "jin.toml", "--x=install.sh", &outside_file, &outside_folder, "missing.sh"],
            vec!["install.sh", "tools"],
            vec!["../declared", "ign.sh", outside_file.as_str()],
        ),
        ("shell string", "jin.toml", vec!["sh", "-c", "install.sh"], vec![], vec!["../declared"]),
        ("check folder", "sub/jin.toml", vec!["sh", "local.sh", "../install.sh"], vec!["sub/local.sh", "install.sh"], vec!["../declared"]),
        ("never covered", "jin.toml", vec!["sh", "jin.toml", "sub/jin.toml", "validation/jin", "validation/jin/receipt", ".jin", ".jin/cache"], vec![], vec!["../declared"]),
        ("duplicates", "jin.toml", vec!["sh", "install.sh", "install.sh", "../declared", "ign.sh", "ign.sh"], vec!["install.sh"], vec!["../declared", "ign.sh"]),
    ];
    let folder = read_folder(&dir.path("")).unwrap();
    for (label, file, words, also, outside) in rows {
        let mut check = check(Kind::Command, None, &words);
        check.cover = Cover::Paths(vec!["src".into()]);
        check.file = file.into();
        check.outside = vec!["../declared".into()];
        let result = command_inputs(&check, &dir.path(""), folder.entries()).unwrap();
        let mut expected = check.clone();
        expected.also = also.into_iter().map(str::to_owned).collect();
        assert_eq!(result.cover, expected, "{label}");
        assert_eq!(result.outside.iter().map(|item| item.entry.as_str()).collect::<Vec<_>>(), outside, "{label}");
        assert!(result.outside.iter().all(|item| matches!(item.state, InputState::File { .. })), "{label}");
    }
}

#[test]
fn an_outside_word_state_follows_its_content() {
    let dir = fixture();
    let check = check(Kind::Command, None, &["sh", "ign.sh"]);
    let folder = read_folder(&dir.path("")).unwrap();
    let read = || command_inputs(&check, &dir.path(""), folder.entries()).unwrap().outside;
    let before = read();
    assert_eq!(before.len(), 1);
    assert_eq!(before[0].entry, "ign.sh");
    assert!(matches!(before[0].state, InputState::File { .. }));
    assert_eq!(before, read());
    fs::write(dir.path("ign.sh"), "changed").unwrap();
    assert_ne!(before[0].state, read()[0].state);
}

#[cfg(unix)]
#[test]
fn a_run_covers_the_file_its_command_names() {
    for supplied_before in [false, true] {
        let dir = fixture();
        let mut check = check(Kind::Command, None, &["sh", "install.sh"]);
        check.cover = Cover::Paths(vec!["src".into()]);
        let run = || {
            let before = supplied_before.then(|| read_covered_code(&check, &dir.path("")).unwrap());
            dir.run_with(&check, &RunOptions { before, ..RunOptions::default() })
        };
        let first = run();
        assert_eq!(first.outcome.verdict, Verdict::Proven, "supplied_before={supplied_before}: {}", first.outcome.reason);
        assert!(first.code_before.is_some(), "supplied_before={supplied_before}");
        fs::write(dir.path("install.sh"), "exit 0\n\n").unwrap();
        git(&dir, &["add", "install.sh"]);
        git(&dir, &["-c", "user.name=t", "-c", "user.email=t@example.invalid", "commit", "-qm", "change script"]);
        let second = run();
        assert_eq!(second.outcome.verdict, Verdict::Proven, "supplied_before={supplied_before}: {}", second.outcome.reason);
        assert!(second.code_before.is_some(), "supplied_before={supplied_before}");
        assert_ne!(first.code_before, second.code_before, "supplied_before={supplied_before}");
    }
}
