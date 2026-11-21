use super::{problem_line, Problem};

#[test]
fn place_what_and_fix_with_two_spaces_between() {
    let p = Problem {
        file: "tensile.toml".to_string(),
        line: 12,
        col: 3,
        what: "unknown key cmd".to_string(),
        fix: "use command".to_string(),
    };
    assert_eq!(problem_line(&p), "tensile.toml:12:3  unknown key cmd  use command");
}

#[test]
fn default_problem_keeps_its_separators() {
    assert_eq!(problem_line(&Problem::default()), ":0:0    ");
}
