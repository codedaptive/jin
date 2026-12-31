use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn cmd_sets_program_args_folder_and_environment() {
    for (program, args, cwd, env, expected_args, expected_env) in [
        (
            "cargo", vec!["build", "--profile", "a b"], "/work/one",
            vec![("ZED".to_owned(), "1".to_owned()), ("ALPHA".to_owned(), "two words".to_owned())],
            vec![OsString::from("build"), OsString::from("--profile"), OsString::from("a b")],
            vec![(OsString::from("ZED"), OsString::from("1")), (OsString::from("ALPHA"), OsString::from("two words"))],
        ),
        ("swift", vec!["test"], "/work/two", vec![], vec![OsString::from("test")], vec![]),
    ] {
        let command = crate::cmd(program, &args, Path::new(cwd), &env);
        assert_eq!(command.program, OsString::from(program));
        assert_eq!(command.args, expected_args, "{program}");
        assert_eq!(command.cwd, Some(PathBuf::from(cwd)), "{program}");
        assert_eq!(command.env, expected_env, "{program}");
    }
}
