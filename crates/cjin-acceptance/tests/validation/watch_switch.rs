// codechi:test validation
use super::*;
use std::{fs, path::Path, thread, time::Duration};

fn set_watch(repo: &Repo, value: &str) {
    let path = repo.root.join("jin.toml");
    let config = fs::read_to_string(&path).unwrap();
    fs::write(path, format!("watch = {value}\n{config}")).unwrap();
}

fn has_mark(parent: &Path) -> bool {
    fs::read_dir(parent).unwrap().any(|entry| {
        entry.unwrap().file_name().to_string_lossy().starts_with("jin-mark-")
    })
}

#[test]
fn default_run_has_no_watch_mark() {
    let repo = Python.repo();
    let scratch = tempfile::tempdir().unwrap();
    let ready = scratch.path().join("ready");
    let release = scratch.path().join("release");
    Python.add(&repo, "held", "", &format!(r#"import os, time
    open({ready:?}, 'x').close()
    while not os.path.exists({release:?}): time.sleep(.01)"#));
    repo.commit();
    let mut cmd = repo.cjin(&["prove", "--full", "--because", "the fixture asks"]);
    cmd.env("TMPDIR", scratch.path()).env("TMP", scratch.path()).env("TEMP", scratch.path());
    let (output, started, marked) = thread::scope(|scope| {
        let running = scope.spawn(|| cmd.output().unwrap());
        while !ready.is_file() && !running.is_finished() {
            thread::sleep(Duration::from_millis(10));
        }
        let started = ready.is_file();
        let marked = has_mark(scratch.path());
        fs::write(&release, "go").unwrap();
        (running.join().unwrap(), started, marked)
    });
    let text = fixture::checked(output, 0);
    assert!(started, "the test did not start: {text}");
    assert!(!marked, "unexpected live watch mark: {text}");
    assert!(!text.contains("cannot-watch"), "{text}");
}

#[test]
fn watch_true_detects_a_mid_run_edit() {
    check_lasting_edit(true);
}

#[test]
fn watch_false_rejects_a_lasting_edit_to_a_read_input() {
    check_lasting_edit(false);
}

fn check_lasting_edit(watch: bool) {
    let repo = Repo::new(&format!(
        "watch = {watch}\n[[runner]]\nname='py'\nkind='pytest'\nprogram='{}'\nroots=['suite']\n",
        on_path::on_path("python3").display()
    ));
    repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
    repo.write("data.txt", "before");
    let scratch = tempfile::tempdir().unwrap();
    let ready = scratch.path().join("ready");
    let release = scratch.path().join("release");
    Python.add(&repo, "reader", "", &format!(r#"import os, time
    content = open('data.txt').read()
    open({ready:?}, 'x').write(content)
    while not os.path.exists({release:?}): time.sleep(.01)"#));
    repo.commit();
    let temp = scratch.path().to_str().unwrap();
    let (result, started, marked) = thread::scope(|scope| {
        let running = scope.spawn(|| repo.json_with_env(
            &["prove", "--full", "--because", "the fixture asks"], 5,
            &[("TMPDIR", temp), ("TMP", temp), ("TEMP", temp)],
        ));
        while !ready.is_file() && !running.is_finished() {
            thread::sleep(Duration::from_millis(10));
        }
        let started = ready.is_file();
        let marked = has_mark(scratch.path());
        repo.write("data.txt", "after");
        fs::write(&release, "go").unwrap();
        (running.join().unwrap(), started, marked)
    });
    assert!(started, "the test did not start: {result}");
    assert_eq!(fs::read_to_string(ready).unwrap(), "before");
    if !watch {
        assert!(!marked, "watch = false created a watch mark folder: {result}");
    } else if !cfg!(windows) {
        assert!(marked, "watch = true did not create a live watch mark folder: {result}");
    }
    assert_eq!(fs::read_to_string(repo.root.join("data.txt")).unwrap(), "after");
    let id = Python.id("reader");
    assert!(report::stopped(&result, "data.txt changed while", &id), "{result}");
    let row = report::test(&result, &id);
    assert_eq!(row["outcome"], "unproven", "{result}");
    assert_eq!(row.get("result_id"), Some(&serde_json::Value::Null), "{result}");
}

#[test]
fn non_boolean_watch_is_bad_config() {
    let repo = Repo::new("watch = 'yes'\n");
    repo.commit();
    let text = repo.text(&["prove"], 4);
    assert!(text.contains("bad-config"), "{text}");
}

#[test]
fn watch_off_sweeps_stale_marks() {
    let repo = Python.repo();
    set_watch(&repo, "false");
    Python.add(&repo, "planned", "", "pass");
    repo.commit();
    let scratch = tempfile::tempdir().unwrap();
    let mut child = std::process::Command::new(std::env::current_exe().unwrap())
        .arg("--list")
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
    let stale = scratch.path().join(format!("jin-mark-{dead}-{now}-{now}-1"));
    let live = scratch.path().join(format!("jin-mark-{}-{now}-{now}-2", std::process::id()));
    fs::create_dir(&stale).unwrap();
    fs::create_dir(&live).unwrap();
    let mut cmd = repo.cjin(&["prove", "--plan"]);
    cmd.env("TMPDIR", scratch.path()).env("TMP", scratch.path()).env("TEMP", scratch.path());
    let text = fixture::run(&mut cmd, 0);
    assert!(!stale.exists(), "prove --plan left the stale mark: {text}");
    assert!(live.is_dir(), "prove --plan removed the live mark: {text}");
    fs::create_dir(&stale).unwrap();
    let mut cmd = repo.cjin(&["version"]);
    cmd.env("TMPDIR", scratch.path()).env("TMP", scratch.path()).env("TEMP", scratch.path());
    let text = fixture::run(&mut cmd, 0);
    assert!(!stale.exists(), "version left the stale mark: {text}");
    assert!(live.is_dir(), "version removed the live mark: {text}");
}

#[test]
fn plan_with_watch_true_makes_no_mark() {
    let repo = Python.repo();
    set_watch(&repo, "true");
    Python.add(&repo, "planned", "", "pass");
    repo.commit();
    let scratch = tempfile::tempdir().unwrap();
    let mut cmd = repo.cjin(&["prove", "--plan"]);
    cmd.env("TMPDIR", scratch.path()).env("TMP", scratch.path()).env("TEMP", scratch.path());
    let text = fixture::run(&mut cmd, 0);
    assert!(!text.contains("cannot-watch"), "{text}");
    assert!(!has_mark(scratch.path()), "--plan left a watch mark folder");
}

fn check_table_watch_mode(mode: &str) {
    let repo = Python.repo();
    set_watch(&repo, &format!("{{ mode = '{mode}' }}"));
    Python.add(&repo, "planned", "", "pass");
    repo.commit();
    let report = repo.json(&["prove", "--full", "--because", "the fixture asks"], 0);
    report::counts(&report, 1);
    let row = report::test(&report, &Python.id("planned"));
    assert_eq!(row["answered"], false, "{report}");
    assert_eq!(row["outcome"], "pass", "{report}");
    assert!(row["result_id"].as_str().is_some_and(|id| !id.is_empty()), "{report}");
}

#[test]
fn table_watch_mode_files_proves_and_saves() {
    check_table_watch_mode("files");
}

#[test]
fn table_watch_mode_directories_proves_and_saves() {
    check_table_watch_mode("directories");
}
