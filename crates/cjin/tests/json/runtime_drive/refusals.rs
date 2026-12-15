// codechi:test rit
use super::*;
use cjin_store::RegistrationIndex;

impl Runtime {
    /// The caller must see EPERM even if it handles the error and exits successfully.
    fn refused(&self, cause: &str, launch: &str) {
        let result = self.dir.0.join("errno");
        self.state.pytest(1, &format!(r#"import errno
    program = {program:?}
    try:
        {launch}
    except OSError as error:
        if error.errno == errno.EPERM:
            open({result:?}, "w").write("EPERM")"#, program = self.program));
        let value = self.state.run(&["prove"], 3);
        let message = value["refusal"].as_str().unwrap();
        assert!(message.contains(self.program.to_str().unwrap()) && message.contains(cause), "{message}");
        assert!(self.state.store().registrations_index().unwrap().is_empty());
        assert_eq!(fs::read_to_string(result).unwrap(), "EPERM");
    }

    fn block_cache(&self) {
        fs::create_dir_all(&self.tools).unwrap();
        fs::write(self.tools.join(".hardened"), "not a directory").unwrap();
    }

    fn seed(&self, bytes: &[u8]) {
        let cache = self.tools.join(".hardened").join(cjin_rows::program_hash(ONE));
        fs::create_dir_all(&cache).unwrap();
        let image = cache.join(NAME);
        fs::write(&image, bytes).unwrap();
        fs::set_permissions(&image, fs::Permissions::from_mode(0o500)).unwrap();
        fs::write(image.with_added_extension("sha256"), cjin_rows::program_hash(TWO)).unwrap();
    }
}

const SPAWN: &str = "os.waitpid(os.posix_spawn(program, [program], os.environ), 0)";

#[test]
fn blocked_cache_prevents_spawn() {
    let tool = Runtime::new(ONE);
    tool.block_cache();
    tool.refused("cannot prepare traced copy", SPAWN);
    assert_eq!(fs::read(&tool.program).unwrap(), ONE);
}

#[test]
fn blocked_cache_prevents_exec() {
    let tool = Runtime::new(ONE);
    tool.block_cache();
    tool.refused("cannot prepare traced copy", "os.execve(program, [program], os.environ)");
}

#[test]
fn still_hardened_copy_is_refused() {
    let tool = Runtime::new(ONE);
    tool.seed(ONE);
    tool.refused("no traceable signature", SPAWN);
}

#[test]
fn different_traceable_bytes_are_refused() {
    let tool = Runtime::new(ONE);
    tool.seed(include_bytes!(concat!(env!("OUT_DIR"), "/plain")));
    tool.refused("hash", SPAWN);
}

#[test]
fn entitled_program_is_refused() {
    Runtime::new(include_bytes!(concat!(env!("OUT_DIR"), "/entitled"))).refused("entitlements", SPAWN);
}

#[test]
fn executable_relative_load_is_refused() {
    Runtime::new(include_bytes!(concat!(env!("OUT_DIR"), "/executable"))).refused("@executable_path", SPAWN);
}

#[test]
fn loader_relative_load_is_refused() {
    Runtime::new(include_bytes!(concat!(env!("OUT_DIR"), "/loader"))).refused("@loader_path", SPAWN);
}
