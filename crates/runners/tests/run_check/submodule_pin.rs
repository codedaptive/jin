use super::support::{check, TempDir};
use checks::Kind;
use receipts::Verdict;
use runners::RunOptions;
use std::fs;
use std::path::Path;
use std::process::Command;

fn git(dir: &Path, args: &[&str]) {
    let output = Command::new("git")
        .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
        .args(args)
        .current_dir(dir)
        .output()
        .unwrap();
    assert!(output.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&output.stderr));
}

#[test]
fn m2c_absent_empty_and_clean_submodule_share_the_pin() {
    let dir = TempDir::new();
    let source = dir.outside("subsrc");
    fs::create_dir(&source).unwrap();
    git(&source, &["init", "-q"]);
    fs::write(source.join("file.txt"), "hello\n").unwrap();
    git(&source, &["add", "file.txt"]);
    git(&source, &["commit", "-qm", "source"]);
    git(&dir.path(""), &["-c", "protocol.file.allow=always", "submodule", "add", source.to_str().unwrap(), "sub"]);
    git(&dir.path(""), &["commit", "-qm", "add submodule"]);

    // The sealed run starts this command, and Windows has no `true` program.
    let command: &[&str] = if cfg!(windows) { &["cmd", "/C", "exit 0"] } else { &["true"] };
    let check = check(Kind::Command, None, command);
    let expected = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
    let options = RunOptions { sealed: true, ..RunOptions::default() };
    for state in ["clean", "empty", "absent"] {
        match state {
            "empty" => {
                git(&dir.path(""), &["submodule", "deinit", "-f", "sub"]);
                assert!(dir.path("sub").is_dir(), "empty submodule folder must exist");
                assert!(fs::read_dir(dir.path("sub")).unwrap().next().is_none(), "submodule folder must be empty");
            }
            "absent" => fs::remove_dir(dir.path("sub")).unwrap(),
            _ => {}
        }
        let hash = runners::cover::read_covered_code(&check, &dir.path("")).unwrap().hash;
        assert_eq!(hash, expected, "{state} submodule must hash at its pin");
        let result = dir.run_with(&check, &options);
        assert_eq!(result.outcome.verdict, Verdict::Proven, "{state}: {}", result.outcome.reason);
        assert_eq!(result.code_before.as_deref(), Some(expected.as_str()), "{state} code_before");
        assert_eq!(result.code_after.as_deref(), Some(expected.as_str()), "{state} code_after");
        assert!(fs::read_dir(dir.outside("scratch")).unwrap().all(|entry|
            !entry.unwrap().file_name().to_string_lossy().starts_with("sealed-")), "{state} sealed copy must be removed");
    }
}
