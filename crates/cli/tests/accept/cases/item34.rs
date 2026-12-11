//! Item 34: init learns cover; learn reports missing cover and unwatched programs.
use crate::support::{cargo_runs, ccjin, git, new_repo, run_case, write_file};

#[test]
#[ignore]
fn helper_reads_fixture() {
    if std::env::var_os("JIN_ACCEPT_LEARN_HELPER").is_some() {
        std::fs::read("fixtures/data.txt").unwrap();
    }
}

#[test]
#[ignore = "acceptance: make accept"]
fn item_34_learn_reports_missing_cover_and_unwatched_program() {
    run_case(34, |w, c| {
        let command = vec![
            std::env::current_exe().unwrap().to_str().unwrap().to_owned(),
            "--ignored".into(), "--exact".into(), "cases::item34::helper_reads_fixture".into(),
            "--nocapture".into(), "--test-threads=1".into(),
        ];
        let check = format!(
            "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {command:?}\ncovers = [\"src/\"]\nenv = {{ JIN_ACCEPT_LEARN_HELPER = \"1\" }}\n"
        );
        let repo = new_repo(w, "thirty-four", &[
            ("jin.toml", &check), ("src/lib.rs", ""),
            ("fixtures/data.txt", "fixture"), ("fixtures/other.txt", "not read"),
        ]);
        let missing = ccjin(w, &repo, &["learn"]);
        c.check(
            missing.code == Some(2) && missing.stdout.contains("jin.toml:")
                && missing.stdout.contains("add \"fixtures/data.txt\" to also"),
            &format!("learn exits 2 and names the fixture and check file, saw {}", missing.shown()),
        );
        write_file(&repo, "jin.toml", &format!("{check}also = [\"fixtures/data.txt\"]\n"));
        let covered = ccjin(w, &repo, &["learn"]);
        c.check(covered.code == Some(0), &format!("learn with also exits 0, saw {}", covered.shown()));

        let Some((program, args)) = unwatched_program(&repo) else {
            c.check(false, "unwatched program clause not shown: this machine cannot run the 32-bit fixture");
            return;
        };
        let mut command = vec![program.clone()];
        command.extend(args);
        write_file(&repo, "jin.toml", &format!(
            "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = {command:?}\ncovers = [\"src/\"]\n"
        ));
        git(w, &repo, &["add", "jin.toml"]);
        let unseen = ccjin(w, &repo, &["learn"]);
        c.check(
            unseen.code == Some(3) && unseen.stdout.contains(&program),
            &format!("learn exits 3 naming {program}, saw {}", unseen.shown()),
        );
    });
}

#[test]
#[ignore = "acceptance: make accept"]
fn item_34_init_learns_unless_disabled() {
    run_case(34, |w, c| {
        let files = [
            ("Cargo.toml", "[workspace]\nmembers = [\"core\"]\n"),
            ("core/Cargo.toml", "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            ("core/src/lib.rs", "pub fn a() {}\n"),
            ("core/tests/t.rs", "#[test] fn t() { std::fs::read(\"../fixtures/data.txt\").unwrap(); }\n"),
            ("fixtures/data.txt", "read"),
            ("fixtures/other.txt", "unread"),
        ];
        let disabled = new_repo(w, "thirty-four-no-learn", &files);
        let before = cargo_runs(w);
        let no_learn = ccjin(w, &disabled, &["init", "--no-learn"]);
        let draft = std::fs::read_to_string(disabled.join("jin.toml")).unwrap_or_default();
        c.check(no_learn.code == Some(0), &format!("init --no-learn exits 0, saw {}", no_learn.shown()));
        c.check(!draft.contains("also"), "init --no-learn writes no also");
        c.check(cargo_runs(w) == before, "init --no-learn runs no cargo test");

        let enabled = new_repo(w, "thirty-four-learn", &files);
        let learned = ccjin(w, &enabled, &["init"]);
        let text = std::fs::read_to_string(enabled.join("jin.toml")).unwrap_or_default();
        c.check(learned.code == Some(0), &format!("init exits 0, saw {}", learned.shown()));
        if learned.stdout.contains("was not watched") {
            c.check(!text.contains("also"), "unwatched init writes no also");
            c.check(learned.stdout.contains("  note: check core-integration is written as drafted:"),
                &format!("unwatched init names the drafted check, saw {}", learned.shown()));
            let shim = w.bin.join(if cfg!(windows) { "cargo.cmd" } else { "cargo" });
            c.check(
                learned.stdout.contains(&format!(
                    "check core-integration is written as drafted: {} was not watched", shim.display()
                )),
                &format!("unwatched init names the world's cargo shim {}, saw {}", shim.display(), learned.shown()),
            );
        } else {
            let integration = text.split("[[check]]").find(|s| s.contains("\"core-integration\"")).unwrap_or("");
            c.check(integration.contains("also   = [\"fixtures/data.txt\"]"),
                &format!("init learns the fixture for core-integration, saw {text}"));
        }
    });
}

/// The real cargo, not the world's shim on PATH, which the tracer cannot enter: a cold build links through
/// `/usr/bin/cc`, so learn runs the check a second time with nothing left to build.
#[cfg(target_os = "macos")]
#[test]
#[ignore = "acceptance: make accept"]
fn item_34_learn_runs_a_cold_cargo_build_twice() {
    run_case(34, |w, c| {
        let test = concat!(
            "#[test] fn t() {\n",
            "    use std::io::Write;\n",
            "    std::fs::read(\"../fixtures/data.txt\").unwrap();\n",
            "    let mut marker = std::fs::OpenOptions::new().create(true).append(true)",
            ".open(\"../learn-runs\").unwrap();\n",
            "    writeln!(marker, \"ran\").unwrap();\n",
            "}\n",
        );
        // RUSTC_WRAPPER empty, so no wrapper sits between cargo and rustc; CARGO_TARGET_DIR inside the repository,
        // since a shared one would make fixtures with the same package name share one test binary.
        let check = format!(
            concat!(
                "[[check]]\nid = \"core\"\nkind = \"test\"\nrunner = \"cargo\"\n",
                "run = {:?}\ncovers = \"package\"\npackage = \"core\"\n",
                "also = [\"fixtures/data.txt\"]\nenv = {{ RUSTC_WRAPPER = \"\", CARGO_TARGET_DIR = \"target\" }}\n",
            ),
            [env!("CARGO"), "test", "-p", "core"]
        );
        let repo = new_repo(w, "thirty-four-cold-cargo", &[
            ("Cargo.toml", "[workspace]\nmembers = [\"core\"]\n"),
            ("core/Cargo.toml", "[package]\nname = \"core\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
            ("core/src/lib.rs", "pub fn a() {}\n"),
            ("core/tests/t.rs", test),
            ("fixtures/data.txt", "fixture"),
            (".gitignore", "target/\nout/\n/learn-runs\n"),
            ("jin.toml", &check),
        ]);
        let learned = ccjin(w, &repo, &["learn"]);
        c.check(learned.code == Some(0), &format!("learn exits 0, saw {}", learned.shown()));
        let runs = std::fs::read_to_string(repo.join("learn-runs")).unwrap_or_default();
        c.check(runs == "ran\nran\n", &format!("the check ran twice, saw marker {runs:?}"));
    });
}

#[cfg(target_os = "macos")]
fn unwatched_program(_: &std::path::Path) -> Option<(String, Vec<String>)> {
    Some(("/bin/sh".into(), vec!["-c".into(), "read line < fixtures/data.txt".into()]))
}

#[cfg(windows)]
fn unwatched_program(_: &std::path::Path) -> Option<(String, Vec<String>)> {
    Some((r"C:\Windows\SysWOW64\cmd.exe".into(), vec!["/d".into(), "/c".into(), "exit 0".into()]))
}

#[cfg(target_os = "linux")]
fn unwatched_program(repo: &std::path::Path) -> Option<(String, Vec<String>)> {
    use std::os::unix::fs::PermissionsExt;
    use std::process::Command;

    // ELF32 i386: open the fixture, read a byte, then exit. No interpreter or libraries.
    let mut elf: Vec<u8> = vec![
        0x7f, b'E', b'L', b'F', 1, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        2, 0, 3, 0, 1, 0, 0, 0, 0x54, 0x80, 0x04, 0x08,
        0x34, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x34, 0, 0x20, 0, 1, 0, 0, 0, 0, 0, 0, 0,
        1, 0, 0, 0, 0, 0, 0, 0, 0, 0x80, 0x04, 0x08, 0, 0x80, 0x04, 0x08,
        0, 0, 0, 0, 0, 0, 0, 0, 5, 0, 0, 0, 0, 0x10, 0, 0,
    ];
    let mut code = vec![
        0xb8, 5, 0, 0, 0, 0xbb, 0, 0, 0, 0, 0x31, 0xc9, 0xcd, 0x80,
        0x89, 0xc3, 0xb8, 3, 0, 0, 0, 0x89, 0xe1, 0xba, 1, 0, 0, 0, 0xcd, 0x80,
        0xb8, 1, 0, 0, 0, 0x31, 0xdb, 0xcd, 0x80,
    ];
    let path_address = 0x08048000_u32 + u32::try_from(elf.len() + code.len()).unwrap();
    code[6..10].copy_from_slice(&path_address.to_le_bytes());
    elf.extend(code);
    elf.extend(b"fixtures/data.txt\0");
    let size = u32::try_from(elf.len()).unwrap().to_le_bytes();
    elf[68..72].copy_from_slice(&size);
    elf[72..76].copy_from_slice(&size);
    let program = repo.join("compat32");
    std::fs::write(&program, elf).unwrap();
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755)).unwrap();
    if !Command::new(&program).current_dir(repo).status().is_ok_and(|s| s.success()) {
        return None;
    }
    Some((program.to_str().unwrap().to_string(), vec![]))
}

#[cfg(not(any(target_os = "macos", target_os = "linux", windows)))]
fn unwatched_program(_: &std::path::Path) -> Option<(String, Vec<String>)> {
    None
}
