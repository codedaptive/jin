use crate::Problem;

fn problem(file: &str, line: usize, col: usize, what: &str, fix: &str) -> Problem {
    Problem { file: file.to_string(), line, col, what: what.to_string(), fix: fix.to_string() }
}

#[test]
fn prints_file_line_col_what_fix_with_two_spaces_between_parts() {
    let p = problem("tensile.toml", 3, 9, "the command is empty", "name the program to run");
    assert_eq!(p.to_string(), "tensile.toml:3:9  the command is empty  name the program to run");
}

#[test]
fn prints_a_nested_file_path_and_multi_digit_positions_as_given() {
    let p = problem("crates/x/tensile.toml", 120, 41, "unknown field `foo`", "remove it");
    assert_eq!(p.to_string(), "crates/x/tensile.toml:120:41  unknown field `foo`  remove it");
}
