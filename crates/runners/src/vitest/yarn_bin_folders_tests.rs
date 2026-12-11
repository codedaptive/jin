use std::path::{Path, PathBuf};

use super::yarn_bin_folders::yarn_bin_folders;

/// Label, the package.json and yarn.json files (path, text), the run's cwd, the expected folders.
type Row = (&'static str, &'static [(&'static str, &'static str)], &'static str, &'static [&'static str]);

const WORKSPACE_ROOT: (&str, &str) = ("/r/package.json", r#"{"private":true,"workspaces":["packages/*"]}"#);
const APP: (&str, &str) = ("/r/packages/app/package.json", r#"{"name":"app"}"#);

#[test]
fn gives_the_bin_folders_yarn_1_exec_puts_first() {
    let rows: [Row; 8] = [
        ("cwd is a root with no workspaces listed", &[("/r/package.json", r#"{"workspaces":[]}"#)], "/r",
            &["/r/node_modules/.bin"]),
        ("member with its own package.json", &[WORKSPACE_ROOT, APP], "/r/packages/app",
            &["/r/packages/app/node_modules/.bin", "/r/node_modules/.bin"]),
        ("folder inside a member", &[WORKSPACE_ROOT, APP], "/r/packages/app/src",
            &["/r/packages/app/node_modules/.bin", "/r/node_modules/.bin"]),
        ("not a member", &[("/r/package.json", r#"{"workspaces":["tools/*"]}"#), APP], "/r/packages/app",
            &["/r/packages/app/node_modules/.bin"]),
        ("no package.json anywhere", &[], "/x/y", &["/x/y/node_modules/.bin"]),
        ("a nearer workspace root not listing it stops the walk",
            &[("/r/package.json", r#"{"workspaces":["**"]}"#),
                ("/r/packages/package.json", r#"{"workspaces":["other/*"]}"#), APP],
            "/r/packages/app", &["/r/packages/app/node_modules/.bin"]),
        ("a root holding only yarn.json with workspaces",
            &[("/r/yarn.json", r#"{"workspaces":["packages/*"]}"#), APP], "/r/packages/app",
            &["/r/packages/app/node_modules/.bin", "/r/node_modules/.bin"]),
        ("a package.json without workspaces hides its folder's yarn.json",
            &[("/r/package.json", r#"{"workspaces":["**"]}"#),
                ("/r/packages/package.json", r#"{"name":"p"}"#),
                ("/r/packages/yarn.json", r#"{"workspaces":["other/*"]}"#), APP],
            "/r/packages/app", &["/r/packages/app/node_modules/.bin", "/r/node_modules/.bin"]),
    ];
    let mut failures = Vec::new();
    for (label, files, cwd, expected) in rows {
        let read = |path: &Path| files.iter().find(|(at, _)| path == Path::new(at)).map(|(_, text)| text.to_string());
        let expected: Vec<PathBuf> = expected.iter().map(PathBuf::from).collect();
        let found = yarn_bin_folders(Path::new(cwd), &read);
        if found != expected {
            failures.push(format!("{label}: {found:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
