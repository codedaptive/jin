// codechi:test zit
use std::{env, fs, process::Command};

#[test]
fn git_call_keeps_the_callers_global_and_system_config_choice() {
    let variables = [
        "HOME",
        "XDG_CONFIG_HOME",
        "USERPROFILE",
        "GIT_CONFIG_GLOBAL",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_SYSTEM",
        "GIT_CONFIG_NOSYSTEM",
    ];
    let mut outcomes = Vec::new();

    for (name, mode, expected_listed) in [
        ("global", "global", false),
        ("parameters", "parameters", true),
        ("system-disabled", "system", true),
        ("system-enabled", "system-only", false),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path();
        let git = |args: &[&str]| {
            let mut command = Command::new("git");
            for (name, _) in env::vars_os() {
                if name.to_ascii_uppercase().as_encoded_bytes().starts_with(b"GIT_") {
                    command.env_remove(name);
                }
            }
            let output = command.current_dir(repo).args(args).output().unwrap();
            assert!(output.status.success(), "{output:?}");
            output
        };
        git(&["init"]);
        fs::write(repo.join("kept.txt"), b"kept\n").unwrap();
        let ignore = repo.join("ignore");
        fs::write(&ignore, b"kept.txt\n").unwrap();
        let config = repo.join("config");
        let ignore_path = ignore.to_string_lossy().replace('\\', "/");
        fs::write(
            &config,
            format!("[core]\n\texcludesFile = {ignore_path}\n"),
        )
        .unwrap();
        let previous = variables.map(|variable| (variable, env::var_os(variable)));
        unsafe {
            env::set_var("HOME", repo);
            env::set_var("XDG_CONFIG_HOME", repo);
            env::set_var("USERPROFILE", repo);
            env::remove_var("GIT_CONFIG_GLOBAL");
            env::remove_var("GIT_CONFIG_PARAMETERS");
            env::remove_var("GIT_CONFIG_SYSTEM");
            env::remove_var("GIT_CONFIG_NOSYSTEM");
            match mode {
                "global" => env::set_var("GIT_CONFIG_GLOBAL", &config),
                "parameters" => env::set_var(
                    "GIT_CONFIG_PARAMETERS",
                    format!("'core.excludesfile'='{ignore_path}'"),
                ),
                "system" => {
                    env::set_var("GIT_CONFIG_SYSTEM", &config);
                    env::set_var("GIT_CONFIG_NOSYSTEM", "1");
                }
                "system-only" => env::set_var("GIT_CONFIG_SYSTEM", &config),
                _ => unreachable!(),
            }
        }
        let (result, _) = cjin_runner::git_call_met(repo, &["ls-files", "-o", "--exclude-standard"], None).unwrap();
        let status = result.status.code();
        let listed = String::from_utf8_lossy(&result.stdout)
            .lines()
            .any(|line| line == "kept.txt");
        for (variable, value) in previous {
            unsafe {
                match value {
                    Some(value) => env::set_var(variable, value),
                    None => env::remove_var(variable),
                }
            }
        }
        outcomes.push((name, status, listed, expected_listed));
    }

    for (name, status, listed, expected_listed) in outcomes {
        assert_eq!(status, Some(0), "{name}: git status");
        assert_eq!(listed, expected_listed, "{name}: kept.txt listing");
    }
}
