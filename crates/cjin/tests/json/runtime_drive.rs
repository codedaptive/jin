//! Each installed program is separate from the private state of the cjin under test.
use super::fixture::{registered, Fixture};
use std::{fs, os::unix::fs::PermissionsExt, path::PathBuf};

mod refusals;

const NAME: &str = "jin-runtime-fixture";
const ONE: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/one"));
const TWO: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/two"));

struct Runtime {
    state: Fixture,
    dir: Fixture,
    program: PathBuf,
    tools: PathBuf,
}

impl Runtime {
    fn new(bytes: &[u8]) -> Self {
        let dir = Fixture::new();
        let state = Fixture::new();
        let repo = cjin_repo_git::open_repo(&std::env::current_dir().unwrap()).unwrap();
        let tools = state.0.join(repo.id).join("tools");
        let program = dir.0.join(NAME);
        let this = Self { state, dir, program, tools };
        this.install(bytes);
        this
    }

    fn install(&self, bytes: &[u8]) {
        let stage = self.dir.0.join("stage");
        fs::write(&stage, bytes).unwrap();
        fs::set_permissions(&stage, fs::Permissions::from_mode(0o700)).unwrap();
        fs::rename(stage, &self.program).unwrap();
    }

    fn runner(&self, args: &str) {
        self.state.pytest(1, &format!(r#"import subprocess
    os.environ["PATH"] = os.environ["JIN_TOOLS"] + ":{dir}:" + os.environ["PATH"]
    child = subprocess.Popen([{args}], stdout=subprocess.PIPE)
    output = child.communicate()[0]
    assert child.returncode == 0
    open("{dir}/output", "wb").write(output)
    copy = os.readlink(os.path.join(os.environ["JIN_TOOLS"], "{NAME}"))
    folder = os.environ["JIN_TRACE_DIR"].split(":")[-1]
    report = b"".join(open(os.path.join(folder, str(pid)), "rb").read() for pid in (os.getpid(), child.pid))
    event = b"Y%d\0%s\0\0{program}\0" % (child.pid, os.fsencode(copy))
    assert event in report"#, dir = self.dir.0.display(), program = self.program.display()));
    }

    fn record(&self) {
        self.runner(&format!("{NAME:?}"));
        assert_eq!(self.state.run(&["prove", "--record"], 0)["ran"], 1);
    }

    fn output(&self) -> String {
        fs::read_to_string(self.dir.0.join("output")).unwrap()
    }

    fn copy(&self) -> PathBuf {
        fs::read_link(self.tools.join(NAME)).unwrap()
    }

    fn replace(&self) {
        let modified = self.program.metadata().unwrap().modified().unwrap();
        assert_eq!(ONE.len(), TWO.len());
        self.install(TWO);
        fs::File::options().write(true).open(&self.program).unwrap().set_modified(modified).unwrap();
    }
}

#[test]
fn path_search_records_the_installed_program() {
    let tool = Runtime::new(ONE);
    tool.record();
    assert_eq!(tool.output(), "one\n");
    registered(&tool.state, &tool.program, 1);
}

#[test]
fn full_path_records_the_installed_program() {
    let tool = Runtime::new(ONE);
    tool.runner(&format!("{:?}", tool.program));
    assert_eq!(tool.state.run(&["prove", "--record"], 0)["ran"], 1);
    assert_eq!(tool.output(), "one\n");
    registered(&tool.state, &tool.program, 1);
}

#[test]
fn signing_leaves_installed_bytes_unchanged() {
    let tool = Runtime::new(ONE);
    tool.record();
    assert_eq!(fs::read(&tool.program).unwrap(), ONE);
}

#[test]
fn unchanged_program_reuses_the_answer() {
    let tool = Runtime::new(ONE);
    tool.record();
    assert_eq!(tool.state.run(&["prove"], 0)["answered"], 1);
}

#[test]
fn replacement_gets_a_new_copy() {
    let tool = Runtime::new(ONE);
    tool.record();
    let first = tool.copy();
    tool.replace();
    tool.state.run(&["prove"], 0);
    let second = tool.copy();
    assert_ne!(first.parent(), second.parent());
    assert!(first.is_file() && second.is_file());
}

#[test]
fn same_size_and_mtime_replacement_reruns() {
    let tool = Runtime::new(ONE);
    tool.record();
    tool.replace();
    assert_eq!(tool.state.run(&["prove"], 0)["ran"], 1);
    assert_eq!(tool.output(), "two\n");
    registered(&tool.state, &tool.program, 1);
}

#[test]
fn shebang_preserves_interpreter_optional_argument_script_and_caller_arguments() {
    let tool = Runtime::new(ONE);
    let script = tool.dir.0.join("script");
    fs::write(&script, format!("#!{} two words\n", tool.program.display())).unwrap();
    fs::set_permissions(&script, fs::Permissions::from_mode(0o700)).unwrap();
    tool.runner(&format!("{script:?}, 'a', 'b'"));
    tool.state.run(&["prove", "--record"], 0);
    assert_eq!(tool.output(), format!("one\n{}\ntwo words\n{}\na\nb\n", tool.program.display(), script.display()));
    registered(&tool.state, &tool.program, 1);
}

#[test]
fn repeated_launch_reuses_a_verified_image() {
    let tool = Runtime::new(ONE);
    tool.state.pytest(1, &format!(r#"import subprocess
    for _ in range(2):
        assert subprocess.check_output([{program:?}]) == b"one\n""#, program = tool.program));
    tool.state.run(&["prove", "--record"], 0);
    let copy = tool.tools.join(".hardened").join(cjin_rows::program_hash(ONE)).join(NAME);
    let hash = fs::read_to_string(copy.with_added_extension("sha256")).unwrap();
    assert_eq!(hash, cjin_rows::program_hash(&fs::read(copy).unwrap()));
}
