use std::path::PathBuf;
use std::process::Command;

use super::scratch_repo::Scratch;
use super::shell_words::shell_words;

const MARKER: &str = "ccjin-live-marker-7f3a";

macro_rules! live_case {
    ($name:ident, $live:expr) => {
        #[test]
        fn $name() {
            if let Some(repo) = std::env::var_os("CCJIN_LIVE_TEST_REPO") {
                let repo = PathBuf::from(repo);
                let home = PathBuf::from(std::env::var_os("CCJIN_LIVE_TEST_HOME").unwrap());
                let mut args = vec!["run".to_owned()];
                if $live {
                    args.push("--live".to_owned());
                }
                let code = crate::run_main_env(
                    &args,
                    &crate::seam::Wired,
                    &repo,
                    Some(&home),
                    None,
                    None,
                    None,
                    0,
                    &crate::moot::MootEnv::default(),
                    &mut std::io::stdout(),
                    &mut std::io::stderr(),
                );
                std::process::exit(i32::from(code));
            }

            let repo = Scratch::repo();
            let home = Scratch::new();
            repo.write("jin.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {:?}\n",
                shell_words("echo ccjin-live-marker-7f3a", "echo ccjin-live-marker-7f3a")
            ));
            repo.commit("live fixture");
            // libtest names a test by its path inside the crate, without the crate's own name.
            let (_, inside) = module_path!().split_once("::").unwrap();
            let test = format!("{inside}::{}", stringify!($name));
            let output = Command::new(std::env::current_exe().unwrap())
                .args([test.as_str(), "--exact", "--nocapture"])
                .env("CCJIN_LIVE_TEST_REPO", &repo.0)
                .env("CCJIN_LIVE_TEST_HOME", &home.0)
                .output().unwrap();
            let stdout = String::from_utf8(output.stdout).unwrap();
            let stderr = String::from_utf8(output.stderr).unwrap();
            assert_eq!(output.status.code(), Some(0), "stdout: {stdout}\nstderr: {stderr}");
            assert!(stdout.contains("demo"), "the child ran no ccjin run: {stdout}\nstderr: {stderr}");
            assert!(!stdout.contains(MARKER), "check output leaked onto stdout: {stdout}");
            assert_eq!(stderr.lines().any(|line| line == MARKER), $live, "stderr: {stderr}");
        }
    };
}

live_case!(run_verb_live_passes_output_to_stderr, true);
live_case!(run_verb_without_live_keeps_output_off_stderr, false);
