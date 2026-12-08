use crate::args::RunArgs;
use crate::seam::{Proving, SeamError, Wired};

use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

#[test]
fn run_verb_ignored_pinning_file_left_out() {
    let mut failures = Vec::new();
    for (name, is_jj, also) in [
        ("git ignored", false, false),
        ("git also", false, true),
        ("jj ignored", true, false),
        ("jj also", true, true),
    ] {
        if is_jj && procio::which("jj").is_none() {
            eprintln!("{name}: skipped, jj not installed");
            continue;
        }
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let run = shell_words("exit 0", "exit 0");
            let also_line = if also { "also = [\"Cargo.lock\"]\n" } else { "" };
            repo.write("jin.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"command\"\nrunner = \"cargo\"\nrun = {run:?}\ncovers = [\"src\"]\nignore = [\"Cargo.lock\"]\n{also_line}"
            ));
            repo.write("src/lib.rs", "covered\n");
            repo.write("Cargo.lock", "pinned\n");
            repo.commit("sparse fixture");
            if is_jj {
                repo.write(".git/jj-test-config.toml", "[user]\nname = \"zit\"\nemail = \"zit@example.invalid\"\n");
                for args in [
                    &["git", "init", "--colocate"][..],
                    &["sparse", "set", "--clear", "--add", "jin.toml", "--add", "src"][..],
                ] {
                    let output = procio::run(&procio::Cmd {
                        args: args.iter().map(|arg| (*arg).into()).collect(),
                        cwd: Some(repo.0.clone()),
                        env: vec![
                            ("HOME".into(), repo.0.clone().into_os_string()),
                            ("XDG_CONFIG_HOME".into(), repo.0.join(".git/test-xdg").into_os_string()),
                            ("JJ_CONFIG".into(), repo.0.join(".git/jj-test-config.toml").into_os_string()),
                            ("GIT_CONFIG_NOSYSTEM".into(), "1".into()),
                            ("GIT_CONFIG_GLOBAL".into(), repo.0.join(".git/no-global-config").into_os_string()),
                        ],
                        env_remove: vec!["GIT_DIR".into(), "GIT_WORK_TREE".into(), "GIT_INDEX_FILE".into()],
                        ..procio::Cmd::new("jj")
                    }).unwrap();
                    assert_eq!(output.code, Some(0), "{name} {args:?}: {output:?}");
                }
            } else {
                let output = repo.git(&["sparse-checkout", "set", "--no-cone", "/jin.toml", "/src/"]);
                assert_eq!(output.code, Some(0), "{name}: {output:?}");
            }
            assert!(!repo.0.join("Cargo.lock").exists(), "{name}");
            assert!(repo.0.join("src/lib.rs").exists(), "{name}");
            let answer = Wired.run(&repo.0, &RunArgs::default());
            if also {
                match answer {
                    Err(SeamError::LeftOut { paths, .. }) => {
                        assert_eq!(paths, vec![("Cargo.lock".into(), vec!["demo".into()])], "{name}");
                    }
                    other => panic!("{name}: expected Cargo.lock left out, got {other:?}"),
                }
            } else {
                assert!(!matches!(answer, Err(SeamError::LeftOut { .. })), "{name}: {answer:?}");
            }
        });
        if result.is_err() { failures.push(name); } else { eprintln!("{name}: passed"); }
    }
    assert!(failures.is_empty(), "failed cases: {failures:?}");
}
