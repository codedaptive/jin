use super::support::{check, TempDir};
use checks::{Cover, Kind};
use runners::cover::read_covered_code;
use std::fs;

macro_rules! pinning_cases {
    ($( $name:ident: $cover:expr, $path:literal => $changed:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let dir = TempDir::new();
                fs::create_dir_all(dir.path("src")).unwrap();
                fs::create_dir_all(dir.path("crates/app/src")).unwrap();
                fs::write(dir.path("src/lib.rs"), "// root source\n").unwrap();
                fs::write(dir.path("Cargo.toml"), "[workspace]\nmembers = [\"crates/*\"]\n").unwrap();
                fs::write(dir.path("crates/app/Cargo.toml"), "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n").unwrap();
                fs::write(dir.path("crates/app/src/lib.rs"), "// app source\n").unwrap();
                fs::write(dir.path("crates/app/tensile.toml"), "# app check\n").unwrap();
                for path in ["Cargo.lock", "rust-toolchain.toml", "README.md"] {
                    fs::write(dir.path(path), "before\n").unwrap();
                }
                let mut check = check(Kind::Test, Some("cargo"), &["cargo", "test"]);
                check.cover = $cover;
                check.file = "crates/app/tensile.toml".into();
                let before = read_covered_code(&check, &dir.path("")).unwrap().hash;
                fs::write(dir.path($path), "after\n").unwrap();
                let after = read_covered_code(&check, &dir.path("")).unwrap().hash;
                assert_eq!(before != after, $changed, "{}: editing {}", stringify!($name), $path);
            }
        )+
    };
}

pinning_cases! {
    paths_lock: Cover::Paths(vec!["src".into()]), "Cargo.lock" => true,
    paths_toolchain: Cover::Paths(vec!["src".into()]), "rust-toolchain.toml" => true,
    package_lock: Cover::Package(None), "Cargo.lock" => true,
    package_toolchain: Cover::Package(None), "rust-toolchain.toml" => true,
    repository_lock: Cover::Repository, "Cargo.lock" => true,
    repository_toolchain: Cover::Repository, "rust-toolchain.toml" => true,
    paths_readme: Cover::Paths(vec!["src".into()]), "README.md" => false,
}
