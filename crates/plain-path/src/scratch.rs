use crate::plain;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

pub(crate) struct Scratch(PathBuf);

impl Scratch {
    pub(crate) fn new(name: &str) -> Self {
        let folder = std::env::temp_dir().join(format!("plain-path-{}-{name}", std::process::id()));
        std::fs::create_dir(&folder).unwrap();
        Self(plain(&folder.canonicalize().unwrap()))
    }

    pub(crate) fn root(&self) -> &Path {
        &self.0
    }

    pub(crate) fn named(&self, suffix: &str) -> OsString {
        let mut named = self.0.clone().into_os_string();
        named.push(std::path::MAIN_SEPARATOR_STR);
        named.push(suffix);
        named
    }

    #[cfg(unix)]
    pub(crate) fn linked(name: &str) -> Self {
        use std::os::unix::fs::symlink;
        let scratch = Self::new(name);
        let root = scratch.root();
        std::fs::create_dir_all(root.join("dir/sub")).unwrap();
        std::fs::write(root.join("dir/file"), "file").unwrap();
        symlink("dir", root.join("link")).unwrap();
        symlink("dir/sub", root.join("deep")).unwrap();
        symlink("file", root.join("dir/flink")).unwrap();
        symlink("nowhere", root.join("dangling")).unwrap();
        symlink("loop", root.join("loop")).unwrap();
        scratch
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(crate) fn absent(error: &std::io::Error) -> bool {
    matches!(
        error.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    )
}
