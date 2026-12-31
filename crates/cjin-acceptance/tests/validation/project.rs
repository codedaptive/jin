// codechi:test validation
//! The same small project expressed as a Cargo package or a pytest suite.

use super::on_path::on_path;
use super::{Python, Repo, Rust};

#[derive(Clone, Copy)]
pub(super) enum Language {
    Rust,
    Python,
}

impl Language {
    pub fn repo(self) -> Repo {
        match self {
            Rust => Repo::cargo(&["suite"], ""),
            Python => {
                let repo = Repo::new(&format!(
                    "[[runner]]\nname='py'\nkind='pytest'\nprogram='{}'\nroots=['suite']\n",
                    on_path("python3").display()
                ));
                repo.write("pytest.ini", "[pytest]\naddopts = --disable-plugin-autoload --assert=plain\n");
                repo
            }
        }
    }

    pub fn id(self, name: &str) -> String {
        match self {
            Rust => format!("rs:suite/test/{name}::test_{name}"),
            Python => format!("py:suite/test_{name}.py::test_{name}"),
        }
    }

    pub fn source(self) -> &'static str {
        match self {
            Rust => "suite/src/value.rs",
            Python => "value.py",
        }
    }

    pub fn value(self, repo: &Repo, number: i32) {
        let declaration = match self {
            Rust => format!("const VALUE: i32 = {number};"),
            Python => format!("VALUE = {number}"),
        };
        repo.write(self.source(), &declaration);
    }

    /// One test depends on production code. Other targets can change independently.
    pub fn sample(self) -> Repo {
        let repo = self.repo();
        self.value(&repo, 1);
        match self {
            Rust => repo.write(
                "suite/tests/one.rs",
                r#"include!("../src/value.rs");
#[test] fn test_one() { assert!(VALUE > 0); }"#,
            ),
            Python => repo.write(
                "suite/test_one.py",
                "from value import VALUE\ndef test_one(): assert VALUE > 0\n",
            ),
        }
        repo
    }

    #[cfg(test)]
    pub fn add(self, repo: &Repo, name: &str, rust: &str, python: &str) {
        match self {
            Rust => repo.write(
                &format!("suite/tests/{name}.rs"),
                &format!("#[test] fn test_{name}() {{ {rust} }}"),
            ),
            Python => repo.write(
                &format!("suite/test_{name}.py"),
                &format!("def test_{name}():\n    {python}\n"),
            ),
        }
    }
}

impl Repo {
    pub fn cargo(roots: &[&str], feedback: &str) -> Self {
        let repo = Self::new(&format!(
            "caller_env=['RUSTC_WRAPPER','CARGO_NET_OFFLINE','CARGO_TARGET_DIR','CARGO_PROFILE_TEST_DEBUG','CARGO_INCREMENTAL']\n\
             [[runner]]\nname='rs'\nkind='cargo'\nroots={roots:?}\n[feedback]\n{feedback}\n"
        ));
        repo.write("Cargo.toml", &format!("[workspace]\nresolver='2'\nmembers={roots:?}\n"));
        for root in roots {
            repo.package(root, "");
        }
        repo
    }

    pub fn test_limit(&self, limit: &str) {
        let path = self.root.join("jin.toml");
        let text = std::fs::read_to_string(&path).unwrap();
        std::fs::write(path, format!("{text}[limits]\ntest = '{limit}'\n")).unwrap();
    }

    pub fn package(&self, name: &str, extra: &str) {
        let thread = std::thread::current();
        let case = thread.name().unwrap_or("drive").replace([':', '_'], "-");
        let package = name.rsplit('/').next().unwrap();
        self.write(
            &format!("{name}/Cargo.toml"),
            &format!("[package]\nname='{package}'\nversion='0.1.0-{case}'\nedition='2021'\n{extra}\n"),
        );
    }
}
