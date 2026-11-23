use super::check_report_from_check_tests::check;
use super::glob_problems::glob_problems;
use checks::{Check, Cover, Problem};

/// A check at `file:line:6` covering `cover`.
fn covering(file: &str, line: usize, cover: Cover) -> Check {
    Check { file: file.into(), line, cover, ..check("demo", &["make", "test"], &[]) }
}

fn items(items: &[&str]) -> Cover {
    Cover::Paths(items.iter().map(|i| (*i).to_string()).collect())
}

/// The problem at `file:line:6` saying `what`.
fn unmatched(file: &str, line: usize, what: &str) -> Problem {
    Problem { file: file.into(), line, col: 6, what: what.into(), fix: "check the pattern".into() }
}

#[test]
fn glob_problems_names_each_glob_matching_no_file() {
    let paths: Vec<String> =
        ["tensile.toml", "src/a.rs", "gen1/x.txt", "validation/tensile/demo/r.json"].map(String::from).to_vec();
    // the case, the checks, and the problems they give against `paths`.
    let rows: [(&str, Vec<Check>, Vec<Problem>); 7] = [
        ("a glob matching a file", vec![covering("tensile.toml", 2, items(&["src/*.rs"]))], vec![]),
        ("a glob matching a folder with files under it", vec![covering("tensile.toml", 2, items(&["gen?"]))], vec![]),
        (
            "a glob matching nothing",
            vec![covering("sub/tensile.toml", 3, items(&["src/*.rs", "sub/*.rs"]))],
            vec![unmatched("sub/tensile.toml", 3, "covers \"sub/*.rs\" matches no file")],
        ),
        (
            "a glob matching only a path under validation/tensile/",
            vec![covering("tensile.toml", 2, items(&["validation/*/demo"]))],
            vec![unmatched("tensile.toml", 2, "covers \"validation/*/demo\" matches no file")],
        ),
        ("a path item matching nothing", vec![covering("tensile.toml", 2, items(&["nothing"]))], vec![]),
        ("the whole repository", vec![covering("tensile.toml", 2, Cover::Repository)], vec![]),
        (
            "two checks in order",
            vec![
                covering("tensile.toml", 7, items(&["b/*.rs", "c/*"])),
                covering("tensile.toml", 2, items(&["a/*.rs"])),
            ],
            vec![
                unmatched("tensile.toml", 7, "covers \"b/*.rs\" matches no file"),
                unmatched("tensile.toml", 7, "covers \"c/*\" matches no file"),
                unmatched("tensile.toml", 2, "covers \"a/*.rs\" matches no file"),
            ],
        ),
    ];
    for (case, checks, want) in rows {
        assert_eq!(glob_problems(&checks, &paths), want, "{case}");
    }
}
