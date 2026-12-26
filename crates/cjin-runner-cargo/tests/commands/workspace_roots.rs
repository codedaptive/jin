// codechi:test zit
use super::*;
use cjin_cases::ToolFault;

fn package_roots_row(row: u8) {
    let Some(dir) = fixture() else { return };
    let top = dir.join("work");
    for folder in ["w/a", "w/b", "x/c", "p/m", "crates/a", "tools/t", "lib", "pkg"] {
        fs::create_dir_all(top.join(folder)).unwrap();
    }
    fs::write(top.join("w/Cargo.toml"), "[workspace]\nmembers=['a','b']\n").unwrap();
    fs::write(top.join("p/Cargo.toml"), "[package]\nname='p'\n[workspace]\nmembers=['m']\n").unwrap();
    if row == 3 {
        fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['crates/a','tools/t']\n").unwrap();
    }
    fs::write(top.join("pkg/Cargo.toml"), "[package]\nname='pkg'\n").unwrap();
    let folders: &[&str] = match row {
        0 => &["w/a", "w/b", "x/c"],
        1 => &["x/c"],
        2 => &["p/m"],
        _ => &["crates/a", "tools/t"],
    };
    let packages: Vec<_> = folders.iter().map(|folder| json!({
        "name": folder.replace('/', "-"), "manifest_path": top.join(folder).join("Cargo.toml"), "dependencies": []
    })).collect();
    let metadata = json!({"workspace_root": top, "packages": packages});
    let answer = if row == 4 {
        format!("echo 'error: could not find `Cargo.toml` in `{}` or any parent directory' >&2\nexit 101", top.join("lib").display())
    } else {
        format!("echo '{metadata}'")
    };
    script(&top.join("cargo"), &format!("echo \"$PWD|$*\" >> '{}/calls'\n{answer}", top.display()));
    tracer_fake::settle(&dir, None);
    let root = match row { 0 | 1 => "w", 2 => "p", 3 => "crates", 5 => "gone", _ => "lib" };
    let result = cjin_runner_cargo::package_roots(&top, &[root.into()]);
    let calls = fs::read_to_string(top.join("calls")).unwrap_or_default();
    match row {
        0 => assert_eq!(result, Ok(vec!["w/a".into(), "w/b".into()])),
        1 => {
            let Err(cjin_runner::RunFault::Failed(error)) = result else { panic!("{result:?}") };
            assert_eq!(ToolFault::from_text(&error).map(|f| f.reason), Some("no-package".into()), "{error}");
        }
        2 => {
            assert_eq!(result, Ok(vec!["p".into()]));
            assert!(calls.is_empty(), "{calls}");
        }
        3 => {
            assert_eq!(result, Ok(vec!["crates/a".into()]));
            assert!(calls.starts_with(&format!("{}|metadata ", top.join("crates").display())), "{calls}");
            assert!(!calls.contains("--manifest-path"), "{calls}");
            assert!(calls.split_whitespace().any(|arg| arg == "--locked"), "{calls}");
        }
        5 => {
            let Err(cjin_runner::RunFault::Failed(error)) = result else { panic!("{result:?}") };
            assert_eq!(ToolFault::from_text(&error).map(|f| f.reason), Some("no-package".into()), "{error}");
            let cause = error.lines().next().unwrap();
            assert!(cause.contains("\"gone\""), "{error}");
            assert!(cause.contains("Cargo.toml"), "{error}");
            assert!(calls.is_empty(), "{calls}");
        }
        _ => {
            let Err(cjin_runner::RunFault::Failed(error)) = result else { panic!("{result:?}") };
            assert!(error.starts_with("4:"), "{error}");
            assert!(error.contains("\"pkg\""), "{error}");
            let fault = ToolFault::from_text(&error).unwrap();
            assert_eq!(fault.reason, "no-package", "{error}");
            assert!(fault.slower_path.contains("jin.toml"), "{error}");
            assert!(fault.slower_path.contains("roots"), "{error}");
            assert_eq!(error.matches("\"lib\"").count(), 1, "{error}");
            let cause = error.lines().next().unwrap();
            assert!(cause.contains("\"lib\""), "{error}");
            assert!(cause.contains("Cargo.toml"), "{error}");
            assert!(calls.starts_with(&format!("{}|metadata ", top.join("lib").display())), "{calls}");
        }
    }
}

macro_rules! rows {
    ($($name:ident: $row:expr),+ $(,)?) => {
        $(#[test] fn $name() { package_roots_row($row); })+
    };
}

rows! {
    workspace_filters_outside_members: 0,
    workspace_with_only_outside_members_is_no_package: 1,
    package_workspace_keeps_package_without_cargo: 2,
    missing_manifest_discovers_ancestor_members: 3,
    missing_manifest_without_ancestor_is_no_package: 4,
    absent_root_folder_is_no_package: 5,
}
