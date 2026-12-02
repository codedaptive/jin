//! Item 34: learning reports missing cover and unwatched programs. This case does not cover `ccjin init`'s part of the item.
use crate::support::{ccjin, git, new_repo, run_case, write_file};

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
