#![cfg(any(target_os = "macos", target_os = "linux"))]

use serde_json::{json, Value};

use super::scratch_repo::Scratch;

#[test]
fn learn_verb_missing_or_untracked_check_file() {
    let mut failures = Vec::new();
    for (untracked, json) in [(false, false), (false, true), (true, false), (true, true)] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            if untracked { repo.write("jin.toml", "not a valid check file"); }
            let args: &[&str] = if json { &["learn", "--json"] } else { &["learn"] };
            let (code, out, err) = repo.run(args);
            assert_eq!(code, 2, "untracked={untracked} json={json}: {out} {err}");
            let expected = match (untracked, json) {
                (false, false) => concat!("ccjin: no jin.toml here\n",
                    "next: add a jin.toml, or run one command: ccjin run -- <command>\n"),
                (false, true) => concat!("{\"verb\":\"learn\",\"error\":\"no jin.toml here\",\"exit\":2,",
                    "\"next\":\"add a jin.toml, or run one command: ccjin run -- <command>\"}\n"),
                (true, false) => concat!("ccjin: jin.toml is not tracked, so ccjin does not read it\n",
                    "next: git add jin.toml, then: ccjin checks\n"),
                (true, true) => concat!("{\"verb\":\"learn\",\"error\":\"not tracked\",\"paths\":[\"jin.toml\"],",
                    "\"exit\":2,\"next\":\"git add jin.toml, then: ccjin checks\"}\n"),
            };
            assert_eq!(out, expected, "untracked={untracked} json={json}");
        });
        if result.is_err() { failures.push((untracked, json)); }
    }
    assert!(failures.is_empty(), "failed cases (untracked, json): {failures:?}");
}

#[test]
#[ignore]
fn helper_reads_fixture() {
    if std::env::var_os("JIN_CLI_LEARN_HELPER").is_some() {
        std::fs::read("fixtures/data.txt").unwrap();
    }
}

#[test]
#[ignore]
fn helper_reads_star_fixture() {
    if std::env::var_os("JIN_CLI_LEARN_STAR").is_some() {
        std::fs::read("fixtures/st*r/data.txt").unwrap();
    }
}

#[test]
fn learn_verb_reports_glob_path_with_nearest_folder_fix() {
    let repo = Scratch::repo();
    let command = vec![
        std::env::current_exe().unwrap().to_str().unwrap().to_owned(),
        "--ignored".into(), "--exact".into(),
        "integration::learn_verb_tests::helper_reads_star_fixture".into(),
        "--nocapture".into(), "--test-threads=1".into(),
    ];
    repo.write("src/main.txt", "source");
    repo.write("fixtures/st*r/data.txt", "fixture");
    repo.write("fixtures/st*r/other.txt", "not read");
    repo.write("fixtures/other.txt", "not read");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {command:?}\ncovers = [\"src/\"]\nenv = {{ JIN_CLI_LEARN_STAR = \"1\" }}\n"
    ));
    repo.commit("learn star fixture");
    let (code, out, err) = repo.run(&["learn"]);
    assert_eq!(code, 2, "{out} {err}");
    assert!(out.contains("check demo read fixtures/st*r/data.txt, which its cover leaves out"), "{out}");
    assert!(out.contains("add \"fixtures\" to also"), "{out}");
}

#[test]
fn learn_verb_reports_reads_outside_cover_and_honors_also() {
    let mut failures = Vec::new();
    for (also, json_output, expected) in [(false, false, 2), (false, true, 2), (true, false, 0), (true, true, 0)] {
        let result = std::panic::catch_unwind(|| {
            let repo = Scratch::repo();
            let command = vec![
                std::env::current_exe().unwrap().to_str().unwrap().to_owned(),
                "--ignored".into(), "--exact".into(),
                "integration::learn_verb_tests::helper_reads_fixture".into(),
                "--nocapture".into(), "--test-threads=1".into(),
            ];
            repo.write("src/main.txt", "source");
            repo.write("fixtures/data.txt", "fixture");
            repo.write("fixtures/other.txt", "not read");
            repo.write("jin.toml", &format!(
                "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {command:?}\ncovers = [\"src/\"]\n{}env = {{ JIN_CLI_LEARN_HELPER = \"1\" }}\n",
                if also { "also = [\"fixtures/data.txt\"]\n" } else { "" },
            ));
            repo.commit("learn fixture");
            let words: &[&str] = if json_output { &["learn", "--json"] } else { &["learn"] };
            let (code, out, err) = repo.run(words);
            assert_eq!(code, expected, "also={also} json={json_output}: {out} {err}");
            if json_output {
                assert_eq!(out.lines().count(), 1, "{out}");
                let answer: Value = serde_json::from_str(&out).unwrap();
                assert_eq!(answer["verb"], json!("learn"), "{out}");
                assert_eq!(answer["exit"], json!(expected), "{out}");
                assert!(answer["next"].is_string(), "{out}");
                if also {
                    assert_eq!(answer["problems"], json!([]), "{out}");
                } else {
                    let problem = &answer["problems"][0];
                    assert_eq!(problem["file"], json!("jin.toml"), "{out}");
                    assert!(problem["fix"].as_str().unwrap().contains("\"fixtures/data.txt\""), "{out}");
                    assert_eq!(answer["next"], problem["fix"], "{out}");
                }
            } else {
                assert!(out.lines().last().unwrap().starts_with("next: "), "also={also}: {out} {err}");
                if !also {
                    assert!(out.contains("add \"fixtures/data.txt\" to also"), "also={also}: {out} {err}");
                    assert!(out.contains("jin.toml:"), "also={also}: {out} {err}");
                }
            }
        });
        if result.is_err() {
            failures.push((also, json_output));
        }
    }
    assert!(failures.is_empty(), "learn cases failed for (also, json)={failures:?}");
}

fn learn_cargo_command(run: &str) -> (u8, String, String) {
    let repo = Scratch::repo();
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"core\"]\n");
    repo.write("core/Cargo.toml", "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    repo.write("core/src/lib.rs", "pub fn a() {}\n");
    repo.write("other/Cargo.toml", "[package]\nname = \"other\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    repo.write("other/src/lib.rs", "pub fn b() {}\n");
    repo.write(".gitignore", "/target\n/Cargo.lock\n");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"core\"\nkind = \"test\"\nrunner = \"cargo\"\nrun = {run:?}\ncovers = \"package\"\npackage = \"core\"\n"
    ));
    repo.commit("cargo learn fixture");
    repo.run(&["learn"])
}

/// A cold cargo workspace with one package, `core`, whose test reads `fixtures/data.txt` and appends `ran` to the
/// gitignored `learn-runs`, one line per run; no jin.toml and nothing committed. Shared with the init ZIT.
#[cfg(target_os = "macos")]
pub(super) fn cold_cargo_workspace(repo: &Scratch) {
    repo.write("Cargo.toml", "[workspace]\nmembers = [\"core\"]\n");
    repo.write("core/Cargo.toml", "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n");
    repo.write("core/src/lib.rs", "pub fn a() {}\n");
    repo.write("core/tests/t.rs", concat!(
        "#[test] fn t() {\n",
        "    use std::io::Write;\n",
        "    std::fs::read(\"../fixtures/data.txt\").unwrap();\n",
        "    let mut marker = std::fs::OpenOptions::new().create(true).append(true)",
        ".open(\"../learn-runs\").unwrap();\n",
        "    writeln!(marker, \"ran\").unwrap();\n",
        "}\n",
    ));
    repo.write("fixtures/data.txt", "fixture");
    repo.write(".gitignore", "/target\n/Cargo.lock\n/learn-runs\n");
}

/// Spec s8: on macOS a cold cargo build is made once more, never a third time. Without a build script the second run
/// finds the build done: exit 0. With one that reruns when `learn-runs` changes, the second run compiles and links
/// again, so its unwatched linker's fix is the Linux one alone: exit 3.
#[cfg(target_os = "macos")]
#[test]
fn learn_verb_runs_a_cold_cargo_build_twice() {
    let rebuild = "fn main() { println!(\"cargo:rerun-if-changed=../learn-runs\"); }\n";
    let folders = "start the tool by a path outside";
    let rows: [(&str, Option<&str>, u8, Option<&str>); 2] = [
        ("built once", None, 0, None),
        ("rebuilt", Some(rebuild), 3, Some("make the learning run on Linux")),
    ];
    for (name, build_rs, expected_code, fix) in rows {
        let repo = Scratch::repo();
        cold_cargo_workspace(&repo);
        if let Some(build_rs) = build_rs {
            repo.write("core/build.rs", build_rs);
        }
        // RUSTC_WRAPPER empty, so no wrapper sits between cargo and rustc; CARGO_TARGET_DIR inside the repository,
        // since the team's shared one would make fixtures with the same package name share one test binary.
        repo.write("jin.toml", &format!(concat!(
            "[[check]]\nid = \"core\"\nkind = \"test\"\nrunner = \"cargo\"\n",
            "run = {:?}\ncovers = \"package\"\npackage = \"core\"\n",
            "also = [\"fixtures/data.txt\"]\nenv = {{ RUSTC_WRAPPER = \"\", CARGO_TARGET_DIR = \"target\" }}\n",
        ), [env!("CARGO"), "test", "-p", "core"]));
        repo.commit("cold cargo learning fixture");
        let (code, out, err) = repo.run(&["learn"]);
        assert_eq!(code, expected_code, "{name}: {out} {err}");
        if let Some(fix) = fix {
            assert!(out.contains(fix), "{name}: {out}");
            assert!(!out.contains(folders), "{name}: {out}");
        }
        assert_eq!(std::fs::read_to_string(repo.0.join("learn-runs")).unwrap(), "ran\nran\n", "{name}");
    }
}

/// Spec s8: a `-p` name cargo cannot select is a command cargo refuses; learn exits 5 and keeps the runner's error.
#[test]
fn learn_verb_exits_5_for_a_package_cargo_cannot_select() {
    let (code, out, err) = learn_cargo_command("cargo test -p other");
    assert_eq!(code, 5, "{out} {err}");
    assert!(out.contains("which cargo cannot select"), "{out} {err}");
}

/// Spec s8: `--exclude` without `--workspace` is a command cargo refuses; learn exits 5 and keeps the runner's error.
#[test]
fn learn_verb_exits_5_for_exclude_without_workspace() {
    let (code, out, err) = learn_cargo_command("cargo test --exclude core");
    assert_eq!(code, 5, "{out} {err}");
    assert!(out.contains("--exclude can only be used together with --workspace"), "{out} {err}");
}

fn assert_no_run_tokens(repo: &Scratch) {
    let mut dirs = vec![repo.0.join(".jin/tmp")];
    while let Some(dir) = dirs.pop() {
        if !dir.exists() { continue; }
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            assert!(!entry.file_name().to_string_lossy().contains("-run-token-"), "{:?}", entry.path());
            if entry.file_type().unwrap().is_dir() { dirs.push(entry.path()); }
        }
    }
}

#[cfg(target_os = "macos")]
#[test]
fn learn_verb_run_token_reused_for_cold_cargo_build() {
    let repo = Scratch::repo();
    cold_cargo_workspace(&repo);
    repo.write(".gitignore", "/target\n/Cargo.lock\n/learn-runs\n/token-marks\n");
    repo.write("core/tests/token.rs", concat!(
        "#[test] fn token() {\n",
        "    use std::io::Write;\n",
        "    let mut marks = std::fs::OpenOptions::new().create(true).append(true)",
        ".open(std::env::var_os(\"JIN_TOKEN_MARKS\").unwrap()).unwrap();\n",
        "    writeln!(marks, \"{}\", std::env::var(\"CCJIN_RUN_TOKEN\").unwrap()).unwrap();\n",
        "}\n",
    ));
    repo.write("jin.toml", &format!(concat!(
        "[[check]]\nid = \"core\"\nkind = \"test\"\nrunner = \"cargo\"\n",
        "run = {:?}\ncovers = \"package\"\npackage = \"core\"\n",
        "also = [\"fixtures/data.txt\"]\nenv = {{ RUSTC_WRAPPER = \"\", CARGO_TARGET_DIR = \"target\", JIN_TOKEN_MARKS = {:?} }}\n",
    ), [env!("CARGO"), "test", "-p", "core"], repo.0.join("token-marks").to_str().unwrap()));
    repo.commit("cold cargo token fixture");
    let (code, out, err) = repo.run(&["learn"]);
    assert_eq!(code, 0, "{out} {err}");
    let marks = std::fs::read_to_string(repo.0.join("token-marks")).unwrap();
    let lines: Vec<_> = marks.lines().collect();
    assert_eq!(lines.len(), 2, "{marks}");
    assert_eq!(lines[0], lines[1]);
    assert!(std::path::Path::new(lines[0]).file_name().unwrap().to_string_lossy().contains("-run-token-"), "{marks}");
    assert_no_run_tokens(&repo);
}

#[test]
#[ignore]
fn helper_records_run_token() {
    if let Some(path) = std::env::var_os("JIN_TOKEN_MARKS") {
        use std::io::Write;
        let mut marks = std::fs::OpenOptions::new().create(true).append(true).open(path).unwrap();
        writeln!(marks, "{}", std::env::var("CCJIN_RUN_TOKEN").unwrap()).unwrap();
    }
}

#[test]
fn learn_verb_run_token_provided_and_cleaned_up() {
    let repo = Scratch::repo();
    let command = vec![
        std::env::current_exe().unwrap().to_str().unwrap().to_owned(),
        "--ignored".into(), "--exact".into(),
        "integration::learn_verb_tests::helper_records_run_token".into(),
        "--nocapture".into(), "--test-threads=1".into(),
    ];
    repo.write("src/main.txt", "source");
    repo.write(".gitignore", "/token-marks\n");
    repo.write("jin.toml", &format!(
        "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {command:?}\ncovers = [\"src/\"]\nenv = {{ JIN_TOKEN_MARKS = {:?} }}\n",
        repo.0.join("token-marks").to_str().unwrap(),
    ));
    repo.commit("command token fixture");
    let (code, out, err) = repo.run(&["learn"]);
    assert_eq!(code, 0, "{out} {err}");
    let marks = std::fs::read_to_string(repo.0.join("token-marks")).unwrap();
    let lines: Vec<_> = marks.lines().collect();
    assert_eq!(lines.len(), 1, "{marks}");
    assert!(std::path::Path::new(lines[0]).file_name().unwrap().to_string_lossy().contains("-run-token-"));
    assert_no_run_tokens(&repo);
}
