// codechi:test zit
#![cfg(target_os = "macos")]

mod common;
#[path = "common/stop_trace.rs"]
mod stop_trace;
mod nested_macos;
mod startup;

use common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, RunSpec, TracedRun, Unseen, UnseenWhy};
use std::collections::BTreeSet;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

const KEYGEN: &str = "/usr/bin/ssh-keygen";
const HELPER_ARGS: [&str; 5] = ["--ignored", "--exact", "helper_reads_files", "--nocapture", "--test-threads=1"];

fn spec(cmd: Cmd, dir: &TempDir) -> RunSpec {
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.hang_window = Duration::from_secs(2);
    spec.limit = Some(Duration::from_secs(60));
    spec.kill_grace = Duration::from_secs(1);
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
        Ok("signed child") => {
            let path = std::env::var_os("JIN_VALIDATED_COPY").unwrap();
            assert!(Command::new(path).args(["--exact", "data.txt"]).status().unwrap().success());
        }
        Ok("missing child") => startup::missing_child(),
        Ok("reap") => startup::reap(),
        Ok("park") => std::thread::sleep(Duration::from_secs(10)),
        Ok("truncate") => startup::truncate(),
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
        Ok("doc test") => assert!(doc_command("JIN_PROXY", "proxy").status().unwrap().success()),
        Ok("proxy") => {
            fs::read(std::env::var_os("JIN_TRACE_A").unwrap()).unwrap();
            panic!("{}", std::os::unix::process::CommandExt::exec(&mut doc_command("JIN_REAL", "spawner")));
        }
        Ok("spawner") => {
            fs::read(std::env::var_os("JIN_TRACE_B").unwrap()).unwrap();
            assert!(doc_command("JIN_LEAF", "child").status().unwrap().success());
        }
        Ok("launcher") => launch_in_place(),
        Ok("outside") => {
            let mut command = Command::new(std::env::var_os("JIN_OUTSIDE").unwrap());
            command.args(HELPER_ARGS).args(["--skip", "data.txt"]).env("JIN_TRACE_HELPER_ROLE", "child");
            match std::env::var("JIN_HOW").unwrap().as_str() {
                "exec" => panic!("{}", std::os::unix::process::CommandExt::exec(&mut command)),
                "spawn" => assert!(command.status().unwrap().success()),
                how => panic!("{how}"),
            }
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
        Ok("argv") => {
            let argv = std::env::var("JIN_ARGV").unwrap();
            let mut words = argv.split('\u{1f}');
            let how = words.next().unwrap();
            let mut command = Command::new(words.next().unwrap());
            command.args(words);
            match how {
                "exec" => panic!("{}", std::os::unix::process::CommandExt::exec(&mut command)),
                "inner" => drop(command.current_dir("inner").status().unwrap()),
                _ => drop(command.status().unwrap()),
            }
        }
        _ => {}
    }
}

#[test]
fn library_validated_child_is_protected() {
    let files = TempDir::new();
    let copy = fs::canonicalize(&files.0).unwrap().join("validated-test");
    fs::copy(std::env::current_exe().unwrap(), &copy).unwrap();
    assert!(Command::new("/usr/bin/codesign").args(["-f", "-s", "-", "-o", "library"]).arg(&copy).status().unwrap().success());
    let mut cmd = helper_cmd("signed child");
    cmd.env.push(("JIN_VALIDATED_COPY".into(), copy.clone().into_os_string()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
    assert_eq!(result.unseen, [Unseen { program: copy, why: UnseenWhy::Protected }]);
}

#[test]
fn traced_run_sees_the_program_and_its_child() {
    for marked in [false, true] {
        let files = TempDir::new();
        let logs = TempDir::new();
        let dir = fs::canonicalize(&files.0).unwrap();
        let mut cmd = helper_cmd("parent");
        if marked {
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

        let result: TracedRun = run_traced(&spec(cmd, &logs), &CleanRun::default());
        assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "marked {marked}");
        let reads: BTreeSet<_> = result.read.into_iter().filter(|path| path.starts_with(&dir)).collect();
        assert_eq!(reads, expected, "marked {marked}");
        assert!(result.unseen.is_empty(), "marked {marked}: {:?}", result.unseen);
    }
}

#[test]
fn traced_run_records_a_read_of_a_missing_file() {
    let files = TempDir::new();
    let logs = TempDir::new();
    let dir = fs::canonicalize(&files.0).unwrap();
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
    for (name, cmd) in [("run program", shell), ("child program", helper_cmd("sh"))] {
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
    let dir = fs::canonicalize(&files.0).unwrap();
    let program = dir.join("mkdir");
    fs::copy("/bin/mkdir", &program).unwrap();
    assert!(Command::new("/usr/bin/codesign").args(["--force", "--sign", "-"]).arg(&program).status().unwrap().success());
    let output = Command::new("/usr/bin/lipo").arg("-archs").arg(&program).output().unwrap();
    let archs = String::from_utf8_lossy(&output.stdout);
    assert!(output.status.success(), "{archs}");
    assert!(archs.split_whitespace().any(|arch| arch == "arm64e"), "{archs}");

    let made = dir.join("made/deeper");
    let mut cmd = Cmd::new(&program);
    cmd.args = vec!["-p".into(), made.clone().into_os_string()];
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
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_TRACE_KEY".into(), key.clone().into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 1 }, "{log}");
    assert!(key.is_file());
    let keygen = PathBuf::from(KEYGEN);
    let named: Vec<_> = result.unseen.iter().filter(|u| u.program == keygen).collect();
    assert_eq!(named, [&Unseen { program: keygen.clone(), why: UnseenWhy::Protected }]);
}

#[test]
fn an_untraced_program_a_test_starts_reads_the_files_its_arguments_name() {
    type Names = &'static [&'static str];
    const UNSEEN: &str = "true:false:echo:printf:sleep:ps:pgrep:kill:uname:date:hostname:id:whoami:vm_stat:sysctl:\
                          sw_vers:getconf:launchctl:lsof";
    let rows: [(&str, &str, Names, Names, Names); 10] = [
        ("sandbox-exec -f", "", &["spawn", "/usr/bin/sandbox-exec", "-f", "profile.sb", "/usr/bin/true"], &["profile.sb"], &[]),
        ("cp", "", &["spawn", "/bin/cp", "from", "to"], &["from"], &["to"]),
        ("mkdir", "", &["spawn", "/bin/mkdir", "-p", "made", "data.txt"], &["data.txt"], &["made"]),
        ("sed -n 1p", "", &["spawn", "/usr/bin/sed", "-n", "1p", "data.txt"], &["data.txt"], &[]),
        ("--file=", "", &["spawn", "/usr/bin/true", "--file=joined.txt"], &["joined.txt"], &[]),
        ("word and folder", "", &["spawn", "/usr/bin/true", "word", "folder", "--dir=folder"], &[], &["word", "folder"]),
        ("accepted unseen", UNSEEN, &["spawn", "/bin/date", "-r", "data.txt"], &["data.txt"], &[]),
        ("start folder", "", &["inner", "/usr/bin/sed", "-n", "1p", "inner.txt"], &["inner/inner.txt"], &["inner.txt"]),
        ("exec", "", &["exec", "/usr/bin/sed", "-n", "1p", "data.txt"], &["data.txt"], &[]),
        ("ar", "", &["spawn", "/usr/bin/ar", "t", "data.txt"], &["data.txt"], &[]),
    ];
    let mut wrong = Vec::new();
    for (row, unseen, argv, read, not_read) in rows {
        let files = TempDir::new();
        let dir = fs::canonicalize(&files.0).unwrap();
        fs::create_dir(dir.join("folder")).unwrap();
        fs::create_dir(dir.join("inner")).unwrap();
        for name in ["from", "profile.sb", "data.txt", "joined.txt", "inner.txt", "inner/inner.txt"] {
            fs::write(dir.join(name), "(invalid profile)\n").unwrap();
        }
        let mut cmd = helper_cmd("argv");
        cmd.cwd = Some(dir.clone());
        cmd.env.push(("JIN_UNSEEN".into(), unseen.into()));
        cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "cc:c++:clang:clang++:ld:ld64:xcrun:ar:*".into()));
        cmd.env.push(("JIN_ARGV".into(), argv.join("\u{1f}").into()));
        let result = run_traced(&spec(cmd, &files), &CleanRun::default());
        let log = fs::read_to_string(files.path("output.log")).unwrap();
        assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{row}: {log}");
        assert!(result.unseen.contains(&Unseen { program: argv[1].into(), why: UnseenWhy::Protected }), "{row}: {:?}", result.unseen);
        wrong.extend(read.iter().filter(|n| !result.read.contains(&dir.join(n))).map(|n| format!("{row}: {n} unread")));
        wrong.extend(not_read.iter().filter(|n| result.read.contains(&dir.join(n))).map(|n| format!("{row}: {n} read")));
    }
    assert_eq!(wrong, Vec::<String>::new());
}

#[test]
fn a_program_the_repository_does_not_build_is_watched_by_its_arguments() {
    let mut wrong = Vec::new();
    for (row, how, built) in [
        ("outside, spawn", "spawn", false),
        ("outside, exec", "exec", false),
        ("built by the repository", "spawn", true),
    ] {
        let repo = TempDir::new();
        let other = TempDir::new();
        let dir = fs::canonicalize(&repo.0).unwrap();
        let program = if built { dir.join("tool") } else { fs::canonicalize(&other.0).unwrap().join("tool") };
        fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
        let data = dir.join("data.txt");
        let child = dir.join("c.txt");
        fs::write(&data, "argument").unwrap();
        fs::write(&child, "internal").unwrap();
        let mut cmd = helper_cmd("outside");
        cmd.program = dir.join("test-binary").into_os_string();
        fs::copy(std::env::current_exe().unwrap(), &cmd.program).unwrap();
        cmd.cwd = Some(dir.clone());
        cmd.env.extend([
            ("JIN_OUTSIDE".into(), program.into_os_string()),
            ("JIN_HOW".into(), how.into()),
            ("JIN_UNSEEN".into(), "".into()),
            ("JIN_SYSTEM_TOOLS".into(), "*".into()),
            ("JIN_TRACE_C".into(), child.clone().into_os_string()),
            ("JIN_BUILT".into(), std::env::join_paths([&dir]).unwrap()),
        ]);
        let result = run_traced(&spec(cmd, &repo), &CleanRun::default());
        let argument_read = result.read.contains(&data);
        let internal_read = result.read.contains(&child);
        if result.report.outcome != (Outcome::Exited { code: 0 }) || !result.unseen.is_empty()
            || internal_read != built || (!built && !argument_read)
        {
            wrong.push(format!("{row}: {:?}, unseen {:?}, data.txt {argument_read}, c.txt {internal_read}",
                result.report.outcome, result.unseen));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

fn launch_in_place() {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    use std::ptr::{null, null_mut};

    let image = CString::new(std::env::var_os("JIN_OUTSIDE").unwrap().as_bytes()).unwrap();
    let args = HELPER_ARGS.map(|arg| CString::new(arg).unwrap());
    let mut argv = vec![image.as_ptr().cast_mut()];
    argv.extend(args.iter().map(|arg| arg.as_ptr().cast_mut()));
    argv.push(null_mut());
    let vars: Vec<_> = std::env::vars_os().map(|(mut key, value)| {
        if key == "JIN_TRACE_HELPER_ROLE" {
            return CString::new("JIN_TRACE_HELPER_ROLE=child").unwrap();
        }
        key.push("=");
        key.push(value);
        CString::new(key.as_bytes()).unwrap()
    }).collect();
    let mut envp: Vec<_> = vars.iter().map(|var| var.as_ptr().cast_mut()).collect();
    envp.push(null_mut());
    let mut attrs = null_mut();
    let mut pid = 0;
    let flags = libc::c_short::try_from(libc::POSIX_SPAWN_SETEXEC).unwrap();
    // SAFETY: attrs is initialized before use; both terminated arrays and their C strings live through spawn.
    unsafe {
        assert_eq!(libc::posix_spawnattr_init(&mut attrs), 0);
        assert_eq!(libc::posix_spawnattr_setflags(&mut attrs, flags), 0);
        let error = libc::posix_spawn(&mut pid, image.as_ptr(), null(), &attrs, argv.as_ptr(), envp.as_ptr());
        libc::posix_spawnattr_destroy(&mut attrs);
        panic!("SETEXEC returned {error}");
    }
}

#[test]
fn the_runners_own_start_in_place_stays_traced() {
    let mut wrong = Vec::new();
    for (row, role) in [
        ("a launcher spawns its interpreter in place", Some("launcher")),
        ("a launcher execs in place", Some("outside")),
        ("python3 reads a repo file", None),
    ] {
        let repo = TempDir::new();
        let other = TempDir::new();
        let dir = fs::canonicalize(&repo.0).unwrap();
        let child = dir.join("c.txt");
        fs::write(&child, "internal").unwrap();
        let mut cmd = if let Some(role) = role {
            let mut cmd = helper_cmd(role);
            cmd.program = other.path("launcher").into_os_string();
            let image = other.path("interpreter");
            fs::copy(std::env::current_exe().unwrap(), &cmd.program).unwrap();
            fs::copy(&cmd.program, &image).unwrap();
            cmd.env.push(("JIN_OUTSIDE".into(), image.into_os_string()));
            cmd.env.push(("JIN_HOW".into(), "exec".into()));
            cmd
        } else {
            let mut cmd = Cmd::new("python3");
            cmd.args = vec!["-c".into(), "open('c.txt').read()".into()];
            cmd
        };
        cmd.cwd = Some(dir.clone());
        cmd.env.extend([
            ("JIN_UNSEEN".into(), "".into()),
            ("JIN_SYSTEM_TOOLS".into(), "*".into()),
            ("JIN_TRACE_C".into(), child.clone().into_os_string()),
            ("JIN_BUILT".into(), std::env::join_paths([&dir]).unwrap()),
        ]);
        let result = run_traced(&spec(cmd, &repo), &CleanRun::default());
        let read = result.read.contains(&child);
        if result.report.outcome != (Outcome::Exited { code: 0 }) || !result.unseen.is_empty() || !read {
            let stub = role.is_none() && std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
                .find_map(|p| fs::canonicalize(p.join("python3")).ok())
                .is_some_and(|p| p.starts_with("/usr/bin"));
            let note = if stub { " (system-protected /usr/bin/python3 stub)" } else { "" };
            wrong.push(format!("{row}{note}: {:?}, unseen {:?}, c.txt {read}", result.report.outcome, result.unseen));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

fn doc_command(key: &str, role: &str) -> Command {
    let mut command = Command::new(std::env::var_os(key).unwrap());
    command.args(HELPER_ARGS).env("JIN_TRACE_HELPER_ROLE", role);
    command
}

#[test]
fn a_doc_test_through_a_proxy_that_execs_the_real_cargo_records_rustdocs_reads() {
    let mut wrong = Vec::new();
    for (row, name, built, expected) in [
        ("rustdoc outside", "rustdoc", false, true),
        ("built by the repository", "tool", true, true),
        ("python3 outside", "python3", false, false),
    ] {
        let repo = TempDir::new();
        let other = TempDir::new();
        let dir = fs::canonicalize(&repo.0).unwrap();
        let outside = fs::canonicalize(&other.0).unwrap();
        let leaf = if built { dir.join(name) } else { outside.join("leaf").join(name) };
        let mut cmd = helper_cmd("doc test");
        cmd.cwd = Some(dir.clone());
        cmd.env.extend([
            ("JIN_UNSEEN".into(), "".into()),
            ("JIN_SYSTEM_TOOLS".into(), "*".into()),
            ("JIN_BUILT".into(), std::env::join_paths([&dir]).unwrap()),
        ]);
        for (key, path) in [
            ("JIN_PROXY", outside.join("proxy/cargo")),
            ("JIN_REAL", outside.join("real/cargo")),
            ("JIN_LEAF", leaf),
        ] {
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::copy(std::env::current_exe().unwrap(), &path).unwrap();
            cmd.env.push((key.into(), path.into_os_string()));
        }
        for (key, file) in [("JIN_TRACE_A", "a.txt"), ("JIN_TRACE_B", "b.txt"), ("JIN_TRACE_C", "c.txt")] {
            fs::write(dir.join(file), file).unwrap();
            cmd.env.push((key.into(), dir.join(file).into_os_string()));
        }
        let result = run_traced(&spec(cmd, &repo), &CleanRun::default());
        let reads = ["a.txt", "b.txt", "c.txt"].map(|file| result.read.contains(&dir.join(file)));
        if result.report.outcome != (Outcome::Exited { code: 0 }) || !result.unseen.is_empty() || reads != [false, false, expected] {
            wrong.push(format!("{row}: {:?}, unseen {:?}, reads [a, b, c] {reads:?}", result.report.outcome, result.unseen));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_hardened_compiler_is_never_watched_by_its_arguments() {
    let files = TempDir::new();
    let dir = fs::canonicalize(&files.0).unwrap();
    fs::write(dir.join("data.txt"), "input").unwrap();
    let mut wrong = Vec::new();
    for name in ["rustc", "rustdoc"] {
        let program = dir.join(name);
        fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
        assert!(Command::new("/usr/bin/codesign").args(["-f", "-s", "-", "-o", "runtime"]).arg(&program).status().unwrap().success());
        for (row, test_run) in [("a build", false), ("a test run", true)] {
            let mut cmd = helper_cmd("argv");
            cmd.cwd = Some(dir.clone());
            cmd.env.push(("JIN_UNSEEN".into(), "".into()));
            cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "*".into()));
            if test_run {
                cmd.env.push(("JIN_BUILT".into(), std::env::join_paths([&dir]).unwrap()));
            }
            let argv = ["spawn", program.to_str().unwrap(), "--exact", "no_such_test", "data.txt"];
            cmd.env.push(("JIN_ARGV".into(), argv.join("\u{1f}").into()));
            let result = run_traced(&spec(cmd, &files), &CleanRun::default());
            let read = result.read.contains(&dir.join("data.txt"));
            if result.report.outcome != (Outcome::Exited { code: 0 }) || read
                || result.unseen != [Unseen { program: program.clone(), why: UnseenWhy::Protected }]
            {
                wrong.push(format!("{name} in {row}: {:?}, unseen {:?}, data.txt {read}", result.report.outcome, result.unseen));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

#[test]
fn a_build_step_runs_cp_as_protected_and_reads_its_file_arguments() {
    let files = TempDir::new();
    let dir = fs::canonicalize(&files.0).unwrap();
    fs::write(dir.join("from"), "cloned").unwrap();
    let mut cmd = helper_cmd("argv");
    cmd.cwd = Some(dir.clone());
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "*".into()));
    cmd.env.push(("JIN_ARGV".into(), ["spawn", "/bin/cp", "from", "to"].join("\u{1f}").into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 });
    assert_eq!(fs::read(dir.join("to")).unwrap(), b"cloned");
    assert_eq!(result.unseen, [Unseen { program: "/bin/cp".into(), why: UnseenWhy::Protected }]);
    assert!(result.read.contains(&dir.join("from")));
    assert!(!result.read.contains(&dir.join("to")));
}

#[test]
fn an_entitlement_only_child_is_traced_not_protected() {
    let files = TempDir::new();
    let dir = fs::canonicalize(&files.0).unwrap();
    let program = dir.join("entitled-test");
    fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
    let plist = dir.join("entitlements.plist");
    fs::write(&plist, r#"<plist version="1.0"><dict><key>com.apple.security.get-task-allow</key><true/></dict></plist>"#).unwrap();
    assert!(Command::new("/usr/bin/codesign")
        .args(["-f", "-s", "-", "--entitlements"])
        .arg(plist).arg(&program).status().unwrap().success());
    fs::write(dir.join("data.txt"), "input").unwrap();
    let mut cmd = helper_cmd("argv");
    cmd.cwd = Some(dir.clone());
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "*".into()));
    let argv = ["spawn", program.to_str().unwrap(), "--exact", "no_such_test", "data.txt"];
    cmd.env.push(("JIN_ARGV".into(), argv.join("\u{1f}").into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{log}");
    assert!(!result.read.contains(&dir.join("data.txt")), "{log}");
    assert!(result.unseen.is_empty(), "{:?}", result.unseen);
}

#[test]
fn a_hardened_program_a_test_starts_is_protected_and_reads_its_file_argument() {
    let files = TempDir::new();
    let dir = fs::canonicalize(&files.0).unwrap();
    let program = dir.join("hardened-test");
    fs::copy(std::env::current_exe().unwrap(), &program).unwrap();
    assert!(Command::new("/usr/bin/codesign").args(["-f", "-s", "-", "-o", "runtime"]).arg(&program).status().unwrap().success());
    fs::write(dir.join("data.txt"), "input").unwrap();
    let mut cmd = helper_cmd("signed child");
    cmd.cwd = Some(dir.clone());
    cmd.env.push(("JIN_VALIDATED_COPY".into(), program.clone().into()));
    cmd.env.push(("JIN_UNSEEN".into(), "".into()));
    cmd.env.push(("JIN_SYSTEM_TOOLS".into(), "*".into()));
    let result = run_traced(&spec(cmd, &files), &CleanRun::default());
    let log = fs::read_to_string(files.path("output.log")).unwrap();
    assert_eq!(result.report.outcome, Outcome::Exited { code: 0 }, "{log}");
    assert_eq!(result.unseen, [Unseen { program, why: UnseenWhy::Protected }]);
    assert!(result.read.contains(&dir.join("data.txt")));
}
