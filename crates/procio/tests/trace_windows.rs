// codechi:test zit
#![cfg(windows)]

mod common;
#[path = "common/stop_trace.rs"]
mod stop_trace;

use common::TempDir;
use procio::{run_traced, CleanRun, Cmd, Outcome, ReadKind, RunSpec, UnseenWhy};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::os::windows::fs::OpenOptionsExt;
use std::path::Path;
use std::process::Command;
use std::time::Duration;

fn normalized(path: &Path) -> String {
    use read_regular::PathKind;
    plain_path::key(path, |e| PathKind::from(e) == PathKind::Absent).unwrap().to_string_lossy().to_lowercase()
}

fn spec(mut cmd: Cmd, dir: &TempDir) -> RunSpec {
    cmd.cwd = Some(dir.0.clone());
    let mut spec = RunSpec::new(cmd, dir.path("output.log"));
    spec.limit = Some(Duration::from_secs(60));
    spec.tick = Duration::from_millis(100);
    spec.alive_every = None;
    spec
}

#[test]
#[ignore]
fn trace_helper() {
    match std::env::var("JIN_TRACE_HELPER").as_deref() {
        Ok("parent") => {
            fs::read("first.txt").unwrap();
            fs::read("second.txt").unwrap();
            let status = Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "trace_helper", "--ignored", "--nocapture"])
                .env("JIN_TRACE_HELPER", "child")
                .status()
                .unwrap();
            assert!(status.success(), "child helper failed: {status}");
        }
        Ok("child") => {
            fs::read("third.txt").unwrap();
        }
        Ok("device") => {
            fs::OpenOptions::new().read(true).write(true).open("nul").unwrap().write_all(b"content").unwrap();
            fs::read("real.txt").unwrap();
        }
        Ok("denied") => {
            assert!(fs::read("denied.txt").is_err());
        }
        Ok("native rename") => native_rename_helper(),
        Ok("native read") => native_read_helper(),
        Ok("remove rename") => {
            fs::remove_file("removed.txt").unwrap();
            fs::rename("from.txt", "to.txt").unwrap();
            assert!(fs::remove_file("missing.txt").is_err());
            assert!(fs::rename("missing-from.txt", "missing-to.txt").is_err());
        }
        Ok("kinds") => {
            assert_eq!(fs::read_dir("listed").unwrap().count(), 1);
            assert!(fs::metadata("statted.txt").unwrap().is_file());
            fs::OpenOptions::new().access_mode(0x1).custom_flags(0x0200_0000).open("opened").unwrap();
            assert!(fs::create_dir("existing").is_err());
        }
        other => panic!("unexpected helper mode: {other:?}"),
    }
}

#[test]
fn run_traced_reports_unusable_temp_folder_without_launching() {
    let Some(root) = std::env::var_os("PROCIO_TRACE_BROKEN_TEMP_ROOT") else {
        let dir = TempDir::new();
        let file = dir.path("not-a-directory");
        fs::write(&file, b"").unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", std::thread::current().name().unwrap()])
            .env("PROCIO_TRACE_BROKEN_TEMP_ROOT", &dir.0)
            .env("TMP", &file)
            .env("TEMP", &file)
            .output().unwrap();
        assert!(output.status.success(), "{output:?}");
        return;
    };
    let root = Path::new(&root);
    let folder = root.join("not-a-directory");
    let error = fs::create_dir(folder.join("probe")).unwrap_err();
    let mut cmd = common::shell("", "echo started > launched");
    cmd.cwd = Some(root.to_owned());
    let traced = run_traced(
        &RunSpec::new(cmd, root.join("output.log")),
        &CleanRun { keep_env: None, scratch_home: true },
    );
    assert_eq!(traced.report.no_temp_folder, Some(procio::NoTempFolder {
        folder, kind: error.kind(), message: error.to_string(),
    }));
    assert!(matches!(traced.report.outcome, Outcome::CouldNotStart { .. }));
    assert!(traced.report.start_failed.is_some());
    assert!(traced.unseen.is_empty());
    assert!(traced.processes.is_empty());
    assert!(!root.join("launched").try_exists().unwrap());
}

macro_rules! traced_job_stop_grace_rows {
    ($(($name:ident, $row:literal)),* $(,)?) => {$(
        #[test]
        fn $name() {
            let output = Command::new(std::env::current_exe().unwrap())
                .args(["--ignored", "--exact", "traced_job_stop_grace_helper", "--test-threads=1"])
                .env("PROCIO_TRACED_JOB_GRACE_ROW", $row)
                .output().unwrap();
            assert!(output.status.success(), "{}: {} {}", $row,
                String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
            assert!(String::from_utf8_lossy(&output.stdout).contains("running 1 test"), "{}: helper did not run", $row);
        }
    )*};
}

traced_job_stop_grace_rows!(
    (traced_job_stop_grace_keeps_completion, "finish"),
    (traced_job_stop_first_seen_late, "late"),
    (traced_job_stop_grace_terminates_tree, "terminate"),
    (traced_job_stop_grace_then_limit, "overlap"),
);

#[test]
#[ignore]
fn traced_job_stop_grace_helper() {
    let row = std::env::var("PROCIO_TRACED_JOB_GRACE_ROW").unwrap();
    let dir = TempDir::new();
    if row == "late" { fs::write(dir.path("linger"), b"").unwrap(); }
    common::batch(&dir, "worker", &[
        "echo boot>boot", ":probe", "if not exist gate goto probe", "echo ack>ack",
        ":reset", "if exist gate goto reset", "echo ready>ready",
        ":wait", "if not exist gate goto wait", "echo done>done",
        "if not exist linger exit /b 0", ":linger", "if not exist release goto linger",
        "echo child_finished>child_finished", "exit /b 0",
    ]);
    let cmd = common::batch(&dir, "parent", &[
        "start /b cmd /c worker.cmd", ":wait", "if not exist done goto wait",
        "echo completed", "echo root>root_done", "exit /b 7",
    ]);
    let mut run_spec = spec(cmd, &dir);
    run_spec.hang_window = Duration::from_secs(120);
    if row == "late" { run_spec.tick = Duration::from_secs(3); }
    if row == "overlap" { run_spec.limit = Some(Duration::from_secs(8)); }
    let root = dir.0.clone();
    let signal_row = row.clone();
    let signal = std::thread::spawn(move || {
        let deadline = std::time::Instant::now() + Duration::from_secs(30);
        while !root.join("boot").exists() {
            assert!(std::time::Instant::now() < deadline, "child did not start");
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::write(root.join("gate"), b"").unwrap();
        while !root.join("ack").exists() {
            assert!(std::time::Instant::now() < deadline, "child did not observe gate");
            std::thread::sleep(Duration::from_millis(10));
        }
        fs::remove_file(root.join("gate")).unwrap();
        while !root.join("ready").exists() {
            assert!(std::time::Instant::now() < deadline, "child did not become ready");
            std::thread::sleep(Duration::from_millis(10));
        }
        if signal_row == "late" {
            fs::write(root.join("gate"), b"").unwrap();
            while !root.join("root_done").exists() {
                assert!(std::time::Instant::now() < deadline, "root did not finish");
                std::thread::sleep(Duration::from_millis(10));
            }
            std::thread::sleep(Duration::from_millis(250));
            procio::request_stop();
            std::thread::sleep(Duration::from_millis(250));
            fs::write(root.join("release"), b"").unwrap();
            return;
        }
        if signal_row == "overlap" { std::thread::sleep(Duration::from_millis(7200)); }
        procio::request_stop();
        if signal_row == "overlap" {
            std::thread::sleep(Duration::from_millis(1400));
        } else if signal_row != "finish" {
            std::thread::sleep(Duration::from_millis(3500));
        }
        fs::write(root.join("gate"), b"").unwrap();
        if signal_row != "finish" { std::thread::sleep(Duration::from_secs(1)); }
    });
    let traced = run_traced(&run_spec, &CleanRun::default());
    signal.join().unwrap();
    if row == "finish" || row == "late" {
        assert!(traced.report.seen.unwrap() >= procio::stop_requested_at().unwrap());
        assert_eq!(traced.report.outcome, Outcome::Told);
        assert!(traced.report.ended_by_jin);
        assert!(dir.path("done").exists());
        if row == "late" { assert!(dir.path("child_finished").exists()); }
        assert!(fs::read_to_string(dir.path("output.log")).unwrap().contains("completed"));
        assert!(traced.read.iter().any(|path| normalized(path) == normalized(&dir.path("done"))));
    } else {
        assert_eq!(traced.report.outcome, Outcome::Told);
        assert!(!dir.path("done").exists(), "child survived the kill boundary");
    }
}

#[repr(C)]
struct NativeRename {
    flags: u32,
    root: *mut std::ffi::c_void,
    name_bytes: u32,
    name: [u16; 1],
}

#[repr(C)]
struct NativeString {
    length: u16,
    maximum_length: u16,
    buffer: *const u16,
}

#[repr(C)]
struct NativeAttributes {
    length: u32,
    root: *mut std::ffi::c_void,
    name: *const NativeString,
    attributes: u32,
    security: *mut std::ffi::c_void,
    quality: *mut std::ffi::c_void,
}

#[link(name = "ntdll")]
extern "system" {
    fn NtSetInformationFile(file: *mut std::ffi::c_void, io: *mut std::ffi::c_void,
        information: *mut std::ffi::c_void, length: u32, class: u32) -> i32;
    fn NtOpenFile(file: *mut *mut std::ffi::c_void, access: u32, attributes: *const NativeAttributes,
        io: *mut std::ffi::c_void, share: u32, options: u32) -> i32;
}

#[link(name = "kernel32")]
extern "system" {
    fn GetFinalPathNameByHandleW(file: *mut std::ffi::c_void, name: *mut u16, length: u32, flags: u32) -> u32;
}

fn native_read_helper() {
    use std::io::Read;
    use std::os::windows::io::{AsRawHandle, FromRawHandle};

    let folder = fs::OpenOptions::new().read(true).custom_flags(0x0200_0000).open(".").unwrap();
    let mut buffer = vec![0u16; 32768];
    // SAFETY: the folder is open and the buffer has the stated capacity.
    let length = unsafe { GetFinalPathNameByHandleW(folder.as_raw_handle(), buffer.as_mut_ptr(), buffer.len() as u32, 2) };
    assert!(length > 0 && (length as usize) < buffer.len(), "native folder: {}", std::io::Error::last_os_error());
    let native = format!("{}\\native-read.txt", String::from_utf16(&buffer[..length as usize]).unwrap());
    assert!(native.starts_with(r"\Device\HarddiskVolume"), "native file: {native}");
    drop(folder);
    let name: Vec<u16> = native.encode_utf16().collect();
    let bytes = u16::try_from(name.len() * 2).unwrap();
    let string = NativeString { length: bytes, maximum_length: bytes, buffer: name.as_ptr() };
    let attributes = NativeAttributes {
        length: std::mem::size_of::<NativeAttributes>() as u32, root: std::ptr::null_mut(), name: &string,
        attributes: 0x40, security: std::ptr::null_mut(), quality: std::ptr::null_mut(),
    };
    let mut handle = std::ptr::null_mut();
    let mut io = [0usize; 2];
    // SAFETY: the name, attributes, output handle and IO status block remain valid throughout the call.
    let status = unsafe { NtOpenFile(&mut handle, 0x0010_0001, &attributes, io.as_mut_ptr().cast(), 7, 0x60) };
    assert_eq!(status, 0, "NtOpenFile: {status:#x}");
    // SAFETY: a successful NtOpenFile returned an owned file handle, transferred to File for closing.
    let mut file = unsafe { fs::File::from_raw_handle(handle) };
    let mut contents = Vec::new();
    file.read_to_end(&mut contents).unwrap();
    assert_eq!(contents, b"native read fixture");
    drop(file);
    fs::write("native-read-result.txt", native).unwrap();
}

#[test]
fn native_device_read_is_kept_unresolved() {
    let dir = TempDir::new();
    fs::write(dir.path("native-read.txt"), b"native read fixture").unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "native read".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.is_empty(), "{:?}", traced.unseen);
    let native = fs::read_to_string(dir.path("native-read-result.txt")).unwrap();
    let expected = Path::new(&native);
    assert!(traced.read.contains(expected), "native read missing: {native:?}, reads: {:?}", traced.read);
    assert!(traced.unresolved.contains(expected), "native read not marked: {native:?}, unresolved: {:?}", traced.unresolved);
}

fn native_rename_helper() {
    use std::os::windows::io::AsRawHandle;

    let form = std::env::var("JIN_NATIVE_RENAME_FORM").unwrap();
    let folder = fs::OpenOptions::new().read(true).custom_flags(0x0200_0000).open("dest").unwrap();
    let mut buffer = vec![0u16; 32768];
    // SAFETY: the open folder handle and writable buffer are valid for this call.
    let length = unsafe { GetFinalPathNameByHandleW(folder.as_raw_handle(), buffer.as_mut_ptr(), buffer.len() as u32, 2) };
    assert!(length > 0 && (length as usize) < buffer.len(), "native folder: {}", std::io::Error::last_os_error());
    let native = String::from_utf16(&buffer[..length as usize]).unwrap();
    assert!(native.starts_with(r"\Device\HarddiskVolume"), "native folder: {native}");
    let volume_relative = &native[native[r"\Device\".len()..].find('\\').unwrap() + r"\Device\".len()..];
    let dos = plain_path::plain(&std::env::current_dir().unwrap().join("dest").canonicalize().unwrap());
    let name = match form.as_str() {
        "device" => format!(r"{native}\to.txt"),
        "volume" => format!(r"{volume_relative}\to.txt"),
        "dos" => format!(r"\??\{}\to.txt", dos.display()),
        "root" => "to.txt".to_owned(),
        _ => panic!("unknown rename form: {form}"),
    };
    let source = fs::OpenOptions::new().access_mode(0x0011_0000).open("from.txt").unwrap();
    let name: Vec<u16> = name.encode_utf16().collect();
    let bytes = name.len() * 2;
    let length = std::mem::offset_of!(NativeRename, name) + bytes;
    let mut information = vec![0usize; length.div_ceil(std::mem::size_of::<usize>())];
    let info = information.as_mut_ptr().cast::<NativeRename>();
    let mut io = [0usize; 2];
    // SAFETY: the aligned buffer covers the header and UTF-16 name, and both handles remain open through the call.
    let status = unsafe {
        (*info).root = if form == "root" { folder.as_raw_handle() } else { std::ptr::null_mut() };
        (*info).name_bytes = bytes as u32;
        std::ptr::copy_nonoverlapping(name.as_ptr(), std::ptr::addr_of_mut!((*info).name).cast::<u16>(), name.len());
        NtSetInformationFile(source.as_raw_handle(), io.as_mut_ptr().cast(), info.cast(), length as u32, 10)
    };
    drop(source);
    drop(folder);
    fs::write("native-result.txt", format!("{status}\n{native}\\to.txt\n")).unwrap();
}

fn native_rename_row(form: &str) {
    let dir = TempDir::new();
    fs::create_dir(dir.path("dest")).unwrap();
    fs::write(dir.path("from.txt"), b"data").unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "native rename".into()));
    cmd.env.push(("JIN_NATIVE_RENAME_FORM".into(), form.into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 }, "{form}");
    assert!(traced.unseen.is_empty(), "{form}: {:?}", traced.unseen);
    let result = fs::read_to_string(dir.path("native-result.txt")).unwrap();
    let mut lines = result.lines();
    let status: i32 = lines.next().unwrap().parse().unwrap();
    let native = lines.next().unwrap();
    eprintln!("native rename {form}: NTSTATUS {:#010x}, destination {native}", status as u32);
    if status != 0 {
        assert!(status < 0, "{form}: unexpected non-error NTSTATUS {status:#x}");
        assert!(dir.path("from.txt").is_file(), "{form}: source vanished after refusal");
        assert!(!dir.path("dest/to.txt").exists(), "{form}: destination exists after refusal");
        assert!(traced.renamed.is_empty(), "{form}: {:?}", traced.renamed);
        return;
    }
    assert!(!dir.path("from.txt").exists(), "{form}");
    assert_eq!(fs::read(dir.path("dest/to.txt")).unwrap(), b"data", "{form}");
    let from = normalized(&dir.path("from.txt"));
    let expected = if form == "device" { native.to_lowercase() } else { normalized(&dir.path("dest/to.txt")) };
    let renamed: BTreeMap<_, _> = traced.renamed.iter().map(|(to, from)| {
        (to.to_string_lossy().to_lowercase(), normalized(from))
    }).collect();
    assert_eq!(renamed, [(expected.clone(), from.clone())].into(), "{form}");
    assert!(traced.processes.values().any(|p| p.renamed.iter().any(|(to, source)|
        to.to_string_lossy().to_lowercase() == expected && normalized(source) == from)), "{form}");
    if form == "device" {
        assert!(!traced.unresolved.iter().any(|path| path.to_string_lossy().eq_ignore_ascii_case(native)), "{form}");
        let (destination, _) = traced.renamed.iter().find(|(to, source)| {
            to.to_string_lossy().to_lowercase() == expected && normalized(source) == from
        }).unwrap();
        assert!(traced.unresolved_rename_to.contains(destination), "{form}: {:?}", traced.unresolved_rename_to);
        for process in traced.processes.values() {
            for (to, source) in &process.renamed {
                if to.to_string_lossy().to_lowercase() == expected && normalized(source) == from {
                    assert!(process.unresolved_rename_to.contains(to), "{form}: {:?}", process.unresolved_rename_to);
                }
            }
        }
    }
}

macro_rules! native_rename_rows {
    ($(($test:ident, $form:literal)),* $(,)?) => {$(
        #[test]
        fn $test() { native_rename_row($form); }
    )*};
}

native_rename_rows!(
    (native_rename_device, "device"),
    (native_rename_volume, "volume"),
    (native_rename_dos, "dos"),
    (native_rename_root, "root"),
);

#[test]
fn traced_run_records_removes_and_renames() {
    let dir = TempDir::new();
    for name in ["removed.txt", "from.txt"] { fs::write(dir.path(name), b"data").unwrap(); }
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "remove rename".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.is_empty(), "{:?}", traced.unseen);
    let removed: BTreeSet<_> = traced.removed.iter().map(|p| normalized(p)).collect();
    let renamed: BTreeMap<_, _> = traced.renamed.iter().map(|(to, from)| (normalized(to), normalized(from))).collect();
    assert_eq!(removed, [normalized(&dir.path("removed.txt"))].into());
    assert_eq!(renamed, [(normalized(&dir.path("to.txt")), normalized(&dir.path("from.txt")))].into());
    assert!(traced.processes.values().any(|p| p.removed.iter().any(|path| normalized(path) == normalized(&dir.path("removed.txt")))));
    assert!(traced.processes.values().any(|p| p.renamed.iter().any(|(to, from)|
        normalized(to) == normalized(&dir.path("to.txt")) && normalized(from) == normalized(&dir.path("from.txt")))));
}

#[test]
fn traces_parent_and_child_reads() {
    let dir = TempDir::new();
    for name in ["first.txt", "second.txt", "third.txt"] {
        fs::write(dir.path(name), "content").unwrap();
    }
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "parent".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let root = normalized(&dir.0);
    let reads: BTreeSet<_> = traced.read.iter().map(|path| normalized(path)).filter(|path| {
        Path::new(path).starts_with(&root)
    }).collect();
    let expected: BTreeSet<_> = ["first.txt", "second.txt", "third.txt"]
        .into_iter().map(|name| normalized(&dir.path(name))).collect();
    assert_eq!(reads, expected);
    assert!(traced.unseen.is_empty(), "unexpected unseen processes: {:?}", traced.unseen);
}

#[test]
fn device_reads_are_not_recorded() {
    let dir = TempDir::new();
    fs::write(dir.path("real.txt"), "content").unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "device".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let reads: BTreeSet<_> = traced.read.iter().map(|path| normalized(path)).collect();
    assert!(reads.contains(&normalized(&dir.path("real.txt"))), "{reads:?}");
    for path in &traced.read {
        if let Some(name) = path.file_name() {
            assert_ne!(name.to_string_lossy().split('.').next().unwrap_or_default().to_lowercase(), "nul", "{path:?}");
        }
    }
}

#[test]
fn tells_a_listed_folder_and_a_statted_path_from_an_opened_file() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("listed")).unwrap();
    fs::write(dir.path("listed").join("member.txt"), "content").unwrap();
    fs::write(dir.path("statted.txt"), "content").unwrap();
    fs::create_dir(dir.path("opened")).unwrap();
    fs::write(dir.path("opened").join("member.txt"), "content").unwrap();
    fs::create_dir(dir.path("existing")).unwrap();
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "kinds".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let kinds: BTreeMap<_, _> = traced.kinds.iter().map(|(path, kind)| (normalized(path), *kind)).collect();
    for (name, expected) in [
        ("listed", ReadKind::List),
        ("statted.txt", ReadKind::Probe),
        ("opened", ReadKind::List),
        ("existing", ReadKind::Probe),
    ] {
        assert_eq!(kinds.get(&normalized(&dir.path(name))), Some(&expected), "{name}");
    }
}

#[test]
fn a_refused_read_is_still_a_read() {
    let dir = TempDir::new();
    let path = dir.path("denied.txt");
    fs::write(&path, "content").unwrap();
    let expected = normalized(&path);
    let deny = Command::new("icacls").arg(&path).args(["/deny", "*S-1-1-0:(R)"]).status().unwrap();
    assert!(deny.success(), "icacls deny failed: {deny}");
    let mut cmd = Cmd::new(std::env::current_exe().unwrap());
    cmd.args = ["--exact", "trace_helper", "--ignored", "--nocapture"].into_iter().map(Into::into).collect();
    cmd.env.push(("JIN_TRACE_HELPER".into(), "denied".into()));
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    let remove = Command::new("icacls").arg(&path).args(["/remove:d", "*S-1-1-0"]).status().unwrap();
    assert!(remove.success(), "icacls remove failed: {remove}");
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    let reads: BTreeSet<_> = traced.read.iter().map(|path| normalized(path)).collect();
    assert!(reads.contains(&expected), "{reads:?}");
}

#[test]
fn names_a_program_that_cannot_be_injected() {
    let dir = TempDir::new();
    let program = Path::new(r"C:\Windows\SysWOW64\cmd.exe");
    assert!(program.is_file(), "C:\\Windows\\SysWOW64\\cmd.exe does not exist");
    let mut cmd = Cmd::new(program.as_os_str());
    cmd.args = ["/d", "/c", "exit 0"].into_iter().map(Into::into).collect();
    let traced = run_traced(&spec(cmd, &dir), &CleanRun::default());
    assert_eq!(traced.report.outcome, Outcome::Exited { code: 0 });
    assert!(traced.unseen.iter().any(|item| {
        item.why == UnseenWhy::NotInjected
            && item.program.file_name().is_some_and(|name| name.to_string_lossy().eq_ignore_ascii_case("cmd.exe"))
    }), "32-bit cmd.exe was not reported as NotInjected: {:?}", traced.unseen);
}
