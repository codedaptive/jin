// codechi:test zit
#![cfg(target_os = "macos")]

mod common;
#[path = "common/stop_trace.rs"]
mod stop_trace;
mod nested_macos;
mod spawn_actions;
mod startup;

use common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, RunSpec, TracedRun, Unseen, UnseenWhy};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

const KEYGEN: &str = "/usr/bin/ssh-keygen";
const HELPER_ARGS: [&str; 5] = ["--ignored", "--exact", "helper_reads_files", "--nocapture", "--test-threads=1"];

fn spec(cmd: Cmd, dir: &TempDir) -> RunSpec {
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(2);
    spec.limit = Some(Duration::from_secs(60));
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

fn helper_cmd(role: &str) -> Cmd {
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = HELPER_ARGS.iter().map(|arg| (*arg).into()).collect();
    cmd.env.push(("JIN_TRACE_HELPER_ROLE".into(), role.into()));
    cmd
}

#[test]
#[ignore]
fn helper_reads_files() {
    match std::env::var("JIN_TRACE_HELPER_ROLE").as_deref() {
        Ok("delay" | "fork" | "leftovers" | "burst" | "announcements" | "image") => startup::child_test(),
        Ok("library validated") => {
            let path = std::env::var_os("JIN_VALIDATED_COPY").unwrap();
            assert!(Command::new(path).args(["--exact", "no_such_test"]).status().unwrap().success());
        }
        Ok("missing child") => startup::missing_child(),
        Ok("reap") => startup::reap(),
        Ok("park") => std::thread::sleep(Duration::from_secs(10)),
        Ok("truncate") => startup::truncate(),
        Ok("remove rename") => {
            let root = PathBuf::from(std::env::var_os("JIN_MUTATION_ROOT").unwrap());
            fs::remove_file(root.join("removed")).unwrap();
            fs::remove_dir(root.join("removed-dir")).unwrap();
            fs::rename(root.join("from"), root.join("to")).unwrap();
            fs::remove_file(root.join(".jin-intact")).unwrap();
            assert!(fs::remove_file(root.join("missing")).is_err());
            assert!(fs::rename(root.join("missing-from"), root.join("missing-to")).is_err());
        },
        Ok("relative mutations") => {
            use std::os::fd::AsRawFd;
            let case = std::env::var("JIN_MUTATION_CASE").unwrap();
            let from = fs::File::open("from-dir").unwrap();
            let to = fs::File::open("to-dir").unwrap();
            let file = std::ffi::CString::new("file").unwrap();
            let dir = std::ffi::CString::new("dir").unwrap();
            let missing = std::ffi::CString::new("missing").unwrap();
            let target = std::ffi::CString::new("target").unwrap();
            let rc = unsafe {
                match case.as_str() {
                    "unlink_cwd" => libc::unlinkat(libc::AT_FDCWD, file.as_ptr(), 0),
                    "unlink_dirfd" => libc::unlinkat(from.as_raw_fd(), file.as_ptr(), 0),
                    "unlink_dir" => libc::unlinkat(from.as_raw_fd(), dir.as_ptr(), libc::AT_REMOVEDIR),
                    "unlink_failed" => libc::unlinkat(from.as_raw_fd(), missing.as_ptr(), 0),
                    "rename" => libc::renameat(from.as_raw_fd(), file.as_ptr(), to.as_raw_fd(), target.as_ptr()),
                    "rename_failed" => libc::renameat(from.as_raw_fd(), missing.as_ptr(), to.as_raw_fd(), target.as_ptr()),
                    "renamex" => libc::renameatx_np(from.as_raw_fd(), file.as_ptr(), to.as_raw_fd(), target.as_ptr(), 0),
                    "renamex_failed" => libc::renameatx_np(from.as_raw_fd(), missing.as_ptr(), to.as_raw_fd(), target.as_ptr(), 0),
                    _ => panic!("unknown mutation case: {case}"),
                }
            };
            assert_eq!(rc, if case.ends_with("_failed") { -1 } else { 0 });
        }
        Ok("renameatx") => {
            use std::os::unix::ffi::OsStrExt;
            let root = PathBuf::from(std::env::var_os("JIN_MUTATION_ROOT").unwrap());
            let from = std::ffi::CString::new(root.join("from").as_os_str().as_bytes()).unwrap();
            let to = std::ffi::CString::new(root.join("to").as_os_str().as_bytes()).unwrap();
            let flags = std::env::var("JIN_RENAME_FLAGS").unwrap().parse::<u32>().unwrap();
            assert_eq!(unsafe { libc::renameatx_np(libc::AT_FDCWD, from.as_ptr(), libc::AT_FDCWD, to.as_ptr(), flags) }, 0);
        }
        Ok("substitutions") => nested_macos::substitutions(),
        Ok("script") => nested_macos::script_run(),
        Ok("inherit") => {
            let tools = std::env::var_os("EXPECTED_TOOLS").unwrap();
            assert_eq!(std::env::var_os("JIN_TOOLS"), Some(tools));
            let logs = TempDir::new();
            let clean = CleanRun { keep_env: Some(vec!["JIN_TOOLS".into()]), scratch_home: false };
            let mut cmd = helper_cmd("inherited tool");
            cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "*".into()));
            let result = run_traced(&spec(cmd, &logs), &clean);
            assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
            assert_eq!(result.unseen, [Unseen { program: PathBuf::from("/usr/bin/true"), why: UnseenWhy::Protected }]);
        }
        Ok("inherited tool") => {
            assert!(Command::new("/usr/bin/true").arg("no_matching_test").status().unwrap().success());
        }
        Ok("report") => nested_macos::report(),
        Ok("tools") => {
            let path = std::env::var_os("SCRIPT").unwrap();
            assert!(Command::new(path).status().unwrap().success());
        }
        Ok("nested") => nested_macos::inner_run(),
        Ok("exec") => nested_macos::exec_child(),
        Ok("parent") => {
            for key in ["JIN_TRACE_A", "JIN_TRACE_B"] {
                fs::read(std::env::var_os(key).unwrap()).unwrap();
            }
            assert!(Command::new(std::env::current_exe().unwrap())
                .args(HELPER_ARGS)
                .env("JIN_TRACE_HELPER_ROLE", "child")
                .status()
                .unwrap()
                .success());
        }
        Ok("child") => {
            fs::read(std::env::var_os("JIN_TRACE_C").unwrap()).unwrap();
        }
        Ok("missing") => {
            let _ = fs::read(std::env::var_os("JIN_TRACE_MISSING").unwrap());
        }
        Ok("entitled") => {
            let key = std::env::var_os("JIN_TRACE_KEY").unwrap();
            let made = Command::new(KEYGEN).args(["-q", "-t", "ed25519", "-N", "", "-f"]).arg(&key).status().unwrap();
            assert!(made.success() && PathBuf::from(&key).is_file());
            let error = std::os::unix::process::CommandExt::exec(Command::new(KEYGEN).arg("-?"));
            panic!("{error}");
        }
        Ok("sh") => {
            assert!(Command::new("/bin/sh").args(["-c", "true"]).status().unwrap().success());
        }
        Ok("cp") => {
            let (from, to) = (std::env::var_os("JIN_CP_FROM").unwrap(), std::env::var_os("JIN_CP_TO").unwrap());
            assert!(Command::new("/bin/cp").arg("-c").arg(&from).arg(&to).status().unwrap().success());
            assert_eq!(fs::read(to).unwrap(), b"cloned");
        }
        Ok("argv") => {
            let argv = std::env::var("JIN_ARGV").unwrap();
            let mut words = argv.split('\u{1f}');
            let how = words.next().unwrap();
            let mut command = Command::new(words.next().unwrap());
            command.args(words);
            match how {
                "exec" => panic!("{}", std::os::unix::process::CommandExt::exec(&mut command)),
                "inner" => drop(command.current_dir("inner").status().unwrap()),
                "setexec" | "fchdir" | "reinit" => spawn_actions::run(how, &command),
                "named" => std::thread::Builder::new().name("argv".into()).spawn(move || {
                    assert!(command.status().unwrap().success());
                }).unwrap().join().unwrap(),
                _ => drop(command.status().unwrap()),
            }
        }
        _ => {}
    }
}

fn codesign(args: &[&str], path: &std::path::Path) {
    let out = Command::new("/usr/bin/codesign").args(args).arg(path).output().unwrap();
    assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
}

#[test]
fn library_validated_child_is_protected() {
    let files = TempDir::new();
    let copy = files.canonical().join("validated-test");
    fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
    codesign(&["-f", "-s", "-", "-o", "library"], &copy);
    let mut cmd = helper_cmd("library validated");
    cmd.env.push(("JIN_VALIDATED_COPY".into(), copy.clone().into_os_string()));
    cmd.env_remove.push("JIN_TOOLS".into());
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
    assert_eq!(result.unseen, [Unseen { program: copy, why: UnseenWhy::Protected }]);
}

macro_rules! renameatx_rows {
    ($(($name:ident, $flags:expr, $swap:expr)),* $(,)?) => {$ (
        #[test]
        fn $name() {
            let files = TempDir::new();
            let root = files.canonical();
            fs::write(root.join("from"), b"first").unwrap();
            if $swap { fs::write(root.join("to"), b"second").unwrap(); }
            let mut cmd = helper_cmd("renameatx");
            cmd.env.push(("JIN_MUTATION_ROOT".into(), root.clone().into_os_string()));
            cmd.env.push(("JIN_RENAME_FLAGS".into(), $flags.to_string().into()));
            let result = run_traced(&spec(cmd, &files), &CleanRun::default());
            assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
            assert!(result.unseen.is_empty(), "{:?}", result.unseen);
            let renamed = if $swap {
                [(root.join("to"), root.join("from")), (root.join("from"), root.join("to"))].into()
            } else {
                [(root.join("to"), root.join("from"))].into()
            };
            let removed: BTreeSet<_> = [].into();
            assert_eq!(result.removed, removed);
            assert_eq!(result.renamed, renamed);
            assert!(result.processes.values().any(|p| p.removed == removed && p.renamed == renamed));
        }
    )*};
}

renameatx_rows!((traced_renameatx_swap, 2u32, true), (traced_renameatx_excl, 4u32, false));

mod native_relative_mutations {
    use super::*;
    use std::collections::BTreeMap;

    macro_rules! rows {
        ($(($name:ident, $case:literal, $removed:expr, $rename:expr)),* $(,)?) => {$ (
            #[test]
            fn $name() {
                let files = TempDir::new();
                let root = files.canonical();
                fs::create_dir(root.join("from-dir")).unwrap();
                fs::create_dir(root.join("to-dir")).unwrap();
                fs::create_dir(root.join("from-dir/dir")).unwrap();
                fs::write(root.join("file"), b"cwd").unwrap();
                fs::write(root.join("from-dir/file"), b"source").unwrap();
                let mut cmd = helper_cmd("relative mutations");
                cmd.cwd = Some(root.clone());
                cmd.env.push(("JIN_MUTATION_CASE".into(), $case.into()));
                let result = run_traced(&spec(cmd, &files), &CleanRun::default());
                assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
                assert!(result.unseen.is_empty(), "{:?}", result.unseen);
                let removed: BTreeSet<_> = $removed.into_iter().map(|p: &str| root.join(p)).collect();
                let renamed: BTreeMap<_, _> = $rename.into_iter()
                    .map(|(from, to): (&str, &str)| (root.join(to), root.join(from))).collect();
                assert_eq!(result.removed, removed);
                assert_eq!(result.renamed, renamed);
                assert!(result.processes.values().any(|p| p.removed == removed && p.renamed == renamed));
            }
        )*};
    }

    rows!(
        (unlinkat_cwd, "unlink_cwd", Some("file"), None),
        (unlinkat_dirfd, "unlink_dirfd", Some("from-dir/file"), None),
        (unlinkat_removedir, "unlink_dir", Some("from-dir/dir"), None),
        (unlinkat_failed, "unlink_failed", None, None),
        (renameat_dirfds, "rename", None, Some(("from-dir/file", "to-dir/target"))),
        (renameat_failed, "rename_failed", None, None),
        (renameatx_dirfds, "renamex", None, Some(("from-dir/file", "to-dir/target"))),
        (renameatx_failed, "renamex_failed", None, None),
    );
}

#[test]
fn traced_run_records_removes_and_renames() {
    let files = TempDir::new();
    let root = files.canonical();
    for name in ["removed", "from", ".jin-intact"] { fs::write(root.join(name), b"data").unwrap(); }
    fs::create_dir(root.join("removed-dir")).unwrap();
    let mut cmd = helper_cmd("remove rename");
    cmd.env.push(("JIN_MUTATION_ROOT".into(), root.clone().into_os_string()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
    assert!(result.unseen.is_empty(), "{:?}", result.unseen);
    let removed: BTreeSet<_> = [root.join("removed"), root.join("removed-dir"), root.join(".jin-intact")].into();
    assert_eq!(result.removed, removed);
    assert_eq!(result.renamed, [(root.join("to"), root.join("from"))].into());
    assert!(result.processes.values().any(|p| p.removed == removed));
    assert!(result.processes.values().any(|p| p.renamed.get(&root.join("to")) == Some(&root.join("from"))));
    for path in [root.join("removed"), root.join("removed-dir"), root.join("from"), root.join("to")] {
        assert!(!result.read.contains(&path));
        assert!(!result.kinds.contains_key(&path));
    }
}

#[test]
fn traced_run_sees_the_program_and_its_child() {
    for marked in [false, true] {
        let files = TempDir::new();
        let logs = TempDir::new();
        let dir = files.canonical();
        let tools = dir.join("tools");
        fs::create_dir(&tools).unwrap();
        let mut cmd = helper_cmd("parent");
        if marked {
            cmd.env.push(("JIN_TOOLS".into(), tools.clone().into()));
            cmd.env.push(("JIN_UNSEEN".into(), "".into()));
            cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "cc:c++:clang:clang++:ld:ld64:xcrun:ar:*".into()));
        }
        let mut expected = BTreeSet::new();
        for (key, name) in [("JIN_TRACE_A", "a.txt"), ("JIN_TRACE_B", "b.txt"), ("JIN_TRACE_C", "c.txt")] {
            let path = dir.join(name);
            fs::write(&path, name).unwrap();
            cmd.env.push((key.into(), path.clone().into_os_string()));
            expected.insert(path);
        }

        let before = Instant::now();
        let result: TracedRun = run_traced(&spec(cmd, &logs), &CleanRun::default());
        let after = Instant::now();
        assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "marked {marked}");
        let seen = result.report.seen.expect("traced exit was not seen");
        assert!((before..=after).contains(&seen), "marked {marked}");
        let reads: BTreeSet<_> = result.read.into_iter().filter(|path| path.starts_with(&dir)).collect();
        assert_eq!(reads, expected, "marked {marked}");
        assert!(result.unseen.is_empty(), "marked {marked}: {:?}", result.unseen);
        assert_eq!(fs::read_dir(&tools).unwrap().count(), 0, "marked {marked}");
    }
}

#[test]
fn traced_run_names_its_trace_folder_with_process_start() {
    let logs = TempDir::new();
    let mut cmd = Cmd::new("/bin/sh");
    cmd.args = vec!["-c".into(), "printf '%s\\n' \"$JIN_TRACE_DIR\"".into()];
    let result = run_traced(&spec(cmd, &logs), &CleanRun::default());
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
    let log = fs::read_to_string(logs.path("output.log")).unwrap();
    let reports = std::path::Path::new(log.trim());
    let folder = reports.parent().unwrap();
    let fields: Vec<_> = folder.file_name().unwrap().to_str().unwrap().strip_prefix("jin-trace-").unwrap().split('-').collect();
    assert_eq!(fields.len(), 4, "{log}");
    assert_eq!(fields[0], std::process::id().to_string());
    assert_eq!(fields[1], procio::own_start().to_string());
}

#[test]
fn traced_run_records_a_read_of_a_missing_file() {
    let files = TempDir::new();
    let logs = TempDir::new();
    let dir = files.canonical();
    let missing = dir.join("missing.txt");
    let mut cmd = helper_cmd("missing");
    cmd.env.push(("JIN_TRACE_MISSING".into(), missing.clone().into_os_string()));

    let result = run_traced(&spec(cmd, &logs), &CleanRun::default());
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
    let reads: BTreeSet<_> = result.read.into_iter().filter(|path| path.starts_with(&dir)).collect();
    assert_eq!(reads, BTreeSet::from([missing]));
}

#[test]
fn protected_program_is_named_never_an_empty_answer() {
    let mut shell = Cmd::new("/bin/sh");
    shell.args = vec!["-c".into(), "true".into()];
    // This run asks for no tools even when the test runner has its own copies.
    for (name, mut cmd) in [("run program", shell), ("child program", helper_cmd("sh"))] {
        cmd.env_remove.push("JIN_TOOLS".into());
        let logs = TempDir::new();
        let result = run_traced(&spec(cmd, &logs), &CleanRun::default());
        assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{name}");
        assert!(
            result.unseen.contains(&Unseen { program: PathBuf::from("/bin/sh"), why: UnseenWhy::Protected }),
            "{name}: {:?}",
            result.unseen
        );
    }
}

#[test]
fn a_signed_arm64e_program_runs_traced_without_crashing() {
    let files = TempDir::new();
    let dir = files.canonical();
    let program = dir.join("mkdir");
    fs::copy("/bin/mkdir", &program).unwrap();
    codesign(&["--force", "--sign", "-"], &program);
    let output = Command::new("/usr/bin/lipo").arg("-archs").arg(&program).output().unwrap();
    let archs = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{archs}");
    assert!(archs.split_whitespace().any(|arch| arch == "arm64e"), "{archs}");

    let made = dir.join("made/deeper");
    let mut cmd = Cmd::new(&program);
    cmd.args = vec!["-p".into(), made.clone().into_os_string()];
    cmd.env_remove.push("JIN_TOOLS".into());
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{log}");
    assert!(made.is_dir());
    assert!(result.unseen.is_empty(), "{:?}", result.unseen);
    assert!(result.read.iter().any(|path| path.starts_with(&dir)), "{:?}", result.read);
}

#[test]
fn an_entitled_program_runs_untraced_and_its_exit_code_reaches_the_test() {
    let files = TempDir::new();
    let key = files.path("key");
    let mut cmd = helper_cmd("entitled");
    cmd.env.push(("JIN_TOOLS".into(), files.0.clone().into()));
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_TRACE_KEY".into(), key.clone().into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 1 }, "{log}");
    assert!(key.is_file());
    let keygen = PathBuf::from(KEYGEN);
    let named: Vec<_> = result.unseen.iter().filter(|u| u.program == keygen).collect();
    assert_eq!(named, [&Unseen { program: keygen.clone(), why: UnseenWhy::Protected }]);
    let refused = Err("cannot prepare traced copy: code signature has entitlements".to_string());
    assert_eq!(result.tool_copies.get(&keygen), Some(&refused));
}

#[test]
fn a_protected_program_never_runs_another_file_of_its_name_from_the_tools_folder() {
    let place: [(&str, fn(&std::path::Path)); 2] = [
        ("link", |cp| std::os::unix::fs::symlink("/usr/bin/false", cp).unwrap()),
        ("file", |cp| {
            fs::copy("/usr/bin/false", cp).unwrap();
        }),
    ];
    for (row, put) in place {
        let files = TempDir::new();
        let dir = files.canonical();
        let tools = dir.join("tools");
        fs::create_dir(&tools).unwrap();
        put(&tools.join("cp"));
        fs::write(dir.join("from"), "cloned").unwrap();
        let mut cmd = helper_cmd("cp");
        cmd.env.push(("JIN_TOOLS".into(), tools.into()));
        cmd.env.push(("JIN_UNSEEN".into(), "".into()));
        cmd.env.push(("JIN_CP_FROM".into(), dir.join("from").into()));
        cmd.env.push(("JIN_CP_TO".into(), dir.join("to").into()));
        let result = run_traced(&spec(cmd, &files), &CleanRun::default());
        let log = fs::read_to_string(files.path("output.log")).unwrap();
        assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{row}: {log}");
    }
}

#[test]
fn a_system_tool_runs_as_itself_untraced_and_no_copy_is_made() {
    let (_files, dir, result) = cp_under("cc:c++:clang:clang++:ld:ld64:xcrun:ar:*");
    assert_eq!(fs::read_dir(dir.join("tools")).unwrap().count(), 0);
    assert!(result.read.contains(&dir.join("from")), "{:?}", result.read);
    let cp = PathBuf::from("/bin/cp");
    let named: Vec<_> = result.unseen.iter().filter(|u| u.program == cp).collect();
    assert_eq!(named, [&Unseen { program: cp.clone(), why: UnseenWhy::Protected }]);
}

#[test]
fn an_untraced_program_a_test_starts_reads_the_files_its_arguments_name() {
    type Names = &'static [&'static str];
    const UNSEEN: &str = "true:false:echo:printf:sleep:ps:pgrep:kill:uname:date:hostname:id:whoami:vm_stat:sysctl:\
                          sw_vers:getconf:launchctl:lsof";
    let rows: [(&str, &str, Names, Names, Names); 12] = [
        ("sandbox-exec -f", "", &["spawn", "/usr/bin/sandbox-exec", "-f", "profile.sb", "/usr/bin/true"], &["profile.sb"], &[]),
        ("sed -n 1p", "", &["spawn", "/usr/bin/sed", "-n", "1p", "data.txt"], &["data.txt"], &[]),
        ("--file=", "", &["spawn", "/usr/bin/true", "--file=joined.txt"], &["joined.txt"], &[]),
        ("word and folder", "", &["spawn", "/usr/bin/true", "word", "folder", "--dir=folder"], &[], &["word", "folder"]),
        ("accepted unseen", UNSEEN, &["spawn", "/bin/date", "-r", "data.txt"], &["data.txt"], &[]),
        ("start folder", "", &["inner", "/usr/bin/sed", "-n", "1p", "inner.txt"], &["inner/inner.txt"], &["inner.txt"]),
        ("exec", "", &["exec", "/usr/bin/sed", "-n", "1p", "data.txt"], &["data.txt"], &[]),
        ("in place", "", &["spawn", "/usr/bin/ar", "t", "data.txt"], &["data.txt"], &[]),
        ("setexec", "", &["setexec", "/usr/bin/sed", "-n", "1p", "data.txt"], &["data.txt"], &[]),
        ("addfchdir", "", &["fchdir", "/usr/bin/sed", "-n", "1p", "inner.txt"], &["inner/inner.txt"], &["inner.txt"]),
        ("init again", "", &["reinit", "/usr/bin/sed", "-n", "1p", "inner.txt"], &["inner.txt"], &["inner/inner.txt"]),
        ("named", "", &["named", "/usr/bin/sed", "-n", "1p", "data.txt"], &["data.txt"], &[]),
    ];
    let mut wrong = Vec::new();
    for (row, unseen, argv, read, not_read) in rows {
        let files = TempDir::new();
        let dir = files.canonical();
        let tools = dir.join("tools");
        fs::create_dir(&tools).unwrap();
        fs::create_dir(dir.join("folder")).unwrap();
        fs::create_dir(dir.join("inner")).unwrap();
        for name in ["profile.sb", "data.txt", "joined.txt", "inner.txt", "inner/inner.txt"] {
            fs::write(dir.join(name), "(invalid profile)\n").unwrap();
        }
        let mut cmd = helper_cmd("argv");
        cmd.cwd = Some(dir.clone());
        cmd.env.push(("JIN_TOOLS".into(), tools.into()));
        cmd.env.push(("JIN_UNSEEN".into(), unseen.into()));
        cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "cc:c++:clang:clang++:ld:ld64:xcrun:ar:*".into()));
        cmd.env.push(("JIN_ARGV".into(), argv.join("\u{1f}").into()));
        if row == "named" {
            cmd.env.push(("JIN_NAMED_READS".into(), "1".into()));
        }
        let result = run_traced(&spec(cmd, &files), &CleanRun::default());
        let log = fs::read_to_string(files.path("output.log")).unwrap();
        assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{row}: {log}");
        let contains = |name: &&str| {
            let path = dir.join(name);
            if row == "named" {
                result.processes.values().any(|process| process.named.get("argv").is_some_and(|paths| paths.contains(&path)))
            } else {
                result.read.contains(&path)
            }
        };
        wrong.extend(read.iter().filter(|n| !contains(n)).map(|n| format!("{row}: {n} unread")));
        wrong.extend(not_read.iter().filter(|n| contains(n)).map(|n| format!("{row}: {n} read")));
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn a_build_step_runs_a_system_tool_through_its_signed_copy_and_is_traced() {
    let (_files, dir, result) = cp_under("ld:ld64:xcrun:ar:ranlib:libtool:strip:dsymutil:codesign");
    assert_eq!(signed_copies(&dir.join("tools"), "cp"), 1);
    assert!(result.read.contains(&dir.join("from")), "{:?}", result.read);
    assert!(!result.unseen.iter().any(|u| u.program == PathBuf::from("/bin/cp")), "{:?}", result.unseen);
}

#[test]
fn a_system_tool_whose_copy_cannot_be_prepared_is_protected() {
    use std::os::unix::fs::PermissionsExt;

    let files = TempDir::new();
    let dir = files.canonical();
    let tools = dir.join("tools");
    fs::create_dir(&tools).unwrap();
    fs::write(dir.join("from"), "cloned").unwrap();
    let mut cmd = helper_cmd("cp");
    cmd.env.push(("JIN_TOOLS".into(), tools.clone().into()));
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "ld:ld64:xcrun:ar:ranlib:libtool:strip:dsymutil:codesign".into()));
    cmd.env.push(("JIN_CP_FROM".into(), dir.join("from").into()));
    cmd.env.push(("JIN_CP_TO".into(), dir.join("to").into()));
    fs::set_permissions(&tools, fs::Permissions::from_mode(0o500)).unwrap();
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    fs::set_permissions(&tools, fs::Permissions::from_mode(0o700)).unwrap();
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert!(log.contains("Operation not permitted"), "{log}");
    let cp = PathBuf::from("/bin/cp");
    assert_eq!(result.unseen, [Unseen { program: cp.clone(), why: UnseenWhy::Protected }]);
    assert!(result.tool_copies.get(&cp).is_some_and(|copy| matches!(copy, Err(reason) if reason.starts_with("cannot prepare traced copy:"))), "{:?}", result.tool_copies);
}

#[test]
fn a_hardened_program_with_no_cause_whose_copy_cannot_be_prepared_is_protected() {
    use std::os::unix::fs::PermissionsExt;

    let files = TempDir::new();
    let dir = files.canonical();
    let tools = dir.join("tools");
    fs::create_dir(&tools).unwrap();
    let copy = dir.join("hardened-test");
    fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
    codesign(&["-f", "-s", "-", "-o", "runtime"], &copy);
    let mut cmd = helper_cmd("library validated");
    cmd.env.push(("JIN_VALIDATED_COPY".into(), copy.clone().into()));
    cmd.env.push(("JIN_TOOLS".into(), tools.clone().into()));
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "ld:ld64:xcrun:ar:ranlib:libtool:strip:dsymutil:codesign".into()));
    fs::set_permissions(&tools, fs::Permissions::from_mode(0o500)).unwrap();
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    fs::set_permissions(&tools, fs::Permissions::from_mode(0o700)).unwrap();
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert!(log.contains("Operation not permitted"), "{log}");
    assert_eq!(result.unseen, [Unseen { program: copy.clone(), why: UnseenWhy::Protected }]);
    assert!(result.tool_copies.get(&copy).is_some_and(|copy| matches!(copy, Err(reason) if reason.starts_with("cannot prepare traced copy:"))), "{:?}", result.tool_copies);
}

#[test]
fn a_hardened_program_a_test_starts_runs_as_itself_untraced_and_no_copy_is_made() {
    let files = TempDir::new();
    let dir = files.canonical();
    let tools = dir.join("tools");
    fs::create_dir(&tools).unwrap();
    let copy = dir.join("hardened-test");
    fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
    codesign(&["-f", "-s", "-", "-o", "runtime"], &copy);
    let mut cmd = helper_cmd("library validated");
    cmd.env.push(("JIN_VALIDATED_COPY".into(), copy.clone().into()));
    cmd.env.push(("JIN_TOOLS".into(), tools.clone().into()));
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "cc:c++:clang:clang++:ld:ld64:xcrun:ar:*".into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{log}");
    assert_eq!(fs::read_dir(&tools).unwrap().count(), 0);
    assert_eq!(result.unseen, [Unseen { program: copy, why: UnseenWhy::Protected }]);
}

fn signed_copies(tools: &std::path::Path, name: &str) -> usize {
    let Ok(hashes) = fs::read_dir(tools.join(".hardened")) else { return 0 };
    hashes.map(|hash| hash.unwrap().path()).filter(|hash| hash.join(name).is_file()).count()
}

fn cp_under(system_tools: &str) -> (TempDir, PathBuf, TracedRun) {
    let files = TempDir::new();
    let dir = files.canonical();
    let tools = dir.join("tools");
    fs::create_dir(&tools).unwrap();
    fs::write(dir.join("from"), "cloned").unwrap();
    let mut cmd = helper_cmd("cp");
    cmd.env.push(("JIN_TOOLS".into(), tools.into()));
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_SYSTEM_TOOLS".into(), system_tools.into()));
    cmd.env.push(("JIN_CP_FROM".into(), dir.join("from").into()));
    cmd.env.push(("JIN_CP_TO".into(), dir.join("to").into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{log}");
    (files, dir, result)
}

#[test]
fn a_protected_interpreter_runs_as_itself_and_is_named() {
    with_tools("script", &["/usr/bin/true"]);
}

#[test]
fn the_child_keeps_its_own_tools_and_recognizes_inherited_tools() {
    with_tools("inherit", &["/usr/bin/true"]);
}

fn with_tools(role: &str, unseen: &[&str]) {
    let files = TempDir::new();
    let mut cmd = helper_cmd(role);
    cmd.env.push(("PATH".into(), files.0.clone().into()));
    cmd.env.push(("JIN_TOOLS".into(), files.0.clone().into()));
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("EXPECTED_TOOLS".into(), files.0.clone().into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{:?}", log.lines().take(8).collect::<Vec<_>>());
    let expected: Vec<_> = unseen.iter().map(|p| Unseen { program: p.into(), why: UnseenWhy::Protected }).collect();
    assert_eq!(result.unseen, expected);
}
