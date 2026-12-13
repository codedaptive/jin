use std::fs;
use std::io;
use std::path::Path;

use checks::MANIFEST_FILE;

use super::has_bin_path::has_bin_path;
use super::has_doc_test::has_doc_test;
use super::has_path_attribute::has_path_attribute;
use super::lib_path::lib_path;
use super::package_lib::package_lib;
use super::package_name::package_name;
use super::reach_package::ReachPackage;
use super::reach_words::reach_words;
use crate::runner::CANNOT_NAME;

const DOC_TEST: &str = "the package holds a doc test";
const PATH_MODULE: &str = "a #[path] module may hold a doc test";
const LIB_PATH_UNREAD: &str = "the library's path in Cargo.toml cannot be read";
const LIB_PATH_PARENT: &str = "the library's path in Cargo.toml goes through ..";

pub(crate) fn reach_command(run: &[String], files: &[String], folder: &Path, at_top: bool) -> Result<Vec<String>, String> {
    let manifest = fs::read_to_string(folder.join(MANIFEST_FILE)).map_err(|_| CANNOT_NAME)?;
    let src = folder.join("src");
    let lib = package_lib(Some(&manifest), src.join("lib.rs").is_file()).ok_or(CANNOT_NAME)?;
    let path = lib_path(&manifest).ok_or(LIB_PATH_UNREAD)?;
    if path.as_deref().is_some_and(|path| path.split('/').any(|part| part == "..")) {
        return Err(LIB_PATH_PARENT.to_string());
    }
    if lib {
        check_docs(folder, &src, path.as_deref())?;
    }
    let own_package = at_top.then(|| package_name(&manifest)).flatten();
    let moved = path.is_some() || has_bin_path(&manifest);
    let package = ReachPackage {
        own_package: own_package.as_deref(),
        own_manifest: &|value| folder.join(value) == folder.join(MANIFEST_FILE),
        lib,
        has_main: &|dir| folder.join(dir).join("main.rs").is_file(),
        moved: &|dir| {
            if moved && Path::new(dir).ends_with("src") {
                return true;
            }
            let root = folder.join(dir);
            root.try_exists().unwrap_or(true) && any_rust_file(&root, has_path_attribute, false).unwrap_or(true)
        },
    };
    reach_words(run, files, &package)
}

fn check_docs(folder: &Path, src: &Path, path: Option<&str>) -> Result<(), String> {
    let mut roots = Vec::new();
    if let Some(path) = path {
        let root = folder.join(Path::new(path).parent().ok_or(LIB_PATH_UNREAD)?);
        if root == folder {
            return check_roots(&[root], true);
        }
        if !root.starts_with(src) {
            roots.push(root);
        }
    }
    if roots.is_empty() || src.try_exists().map_err(|_| CANNOT_NAME)? {
        roots.push(src.to_path_buf());
    }
    check_roots(&roots, false)
}

fn check_roots(roots: &[std::path::PathBuf], package_scan: bool) -> Result<(), String> {
    let scan = |matches: fn(&str) -> bool, reason: &str| {
        for root in roots {
            if any_rust_file(root, matches, package_scan).map_err(|_| CANNOT_NAME)? {
                return Err(reason.to_string());
            }
        }
        Ok(())
    };
    scan(has_path_attribute, PATH_MODULE)?;
    scan(has_doc_test, DOC_TEST)
}

fn any_rust_file(dir: &Path, matches: fn(&str) -> bool, package_scan: bool) -> io::Result<bool> {
    let mut paths: Vec<_> = fs::read_dir(dir)?.map(|entry| entry.map(|entry| entry.path())).collect::<io::Result<_>>()?;
    paths.sort();
    for path in paths {
        let found = if path.metadata()?.is_dir() {
            if package_scan && path.file_name().is_some_and(|name| name.to_string_lossy().starts_with('.')) {
                continue;
            }
            any_rust_file(&path, matches, package_scan)?
        } else {
            path.extension().is_some_and(|extension| extension == "rs") && matches(&fs::read_to_string(&path)?)
        };
        if found {
            return Ok(true);
        }
    }
    Ok(false)
}
