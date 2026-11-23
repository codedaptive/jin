use super::support::{check, TempDir};
use checks::{Cover, Kind};
use runners::cover::read_covered_code;
use std::fs;

macro_rules! hash_edit_cases {
    ($( $name:ident: $cover:literal, $path:literal => $changed:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $name() {
                let dir = TempDir::new();
                for path in [
                    "src/a.rs",
                    "src/sub/b.rs",
                    "README.md",
                    "crates/app/src/lib.rs",
                    "crates/app/Cargo.toml",
                    "validation/tensile/r",
                ] {
                    let file = dir.path(path);
                    fs::create_dir_all(file.parent().unwrap()).unwrap();
                    fs::write(file, "before\n").unwrap();
                }
                let mut check = check(Kind::Command, None, &["true"]);
                check.cover = Cover::Paths(vec![$cover.into()]);
                let before = read_covered_code(&check, &dir.path("")).unwrap().hash;
                fs::write(dir.path($path), "after\n").unwrap();
                let after = read_covered_code(&check, &dir.path("")).unwrap().hash;
                assert_eq!(before != after, $changed, "cover {}, edit {}", $cover, $path);
            }
        )+
    };
}

hash_edit_cases! {
    matching_file: "src/*.rs", "src/a.rs" => true,
    star_does_not_cross_folder: "src/*.rs", "src/sub/b.rs" => false,
    nonmatching_root_file: "src/*.rs", "README.md" => false,
    matching_folder_descendant: "crates/*/src", "crates/app/src/lib.rs" => true,
    outside_matching_folder: "crates/*/src", "crates/app/Cargo.toml" => false,
    never_covered: "*", "validation/tensile/r" => false,
    matching_root_file: "*", "README.md" => true,
}
