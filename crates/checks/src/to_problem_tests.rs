use crate::line_index::LineIndex;
use crate::to_problem::to_problem;
use crate::value_error::ValueError;
use crate::Problem;

#[test]
fn places_the_error_at_its_line_and_column_with_its_what_and_fix() {
    let text = "[[check]]\nid = \"a\"\nrun = \"\"\n";
    let e = ValueError { at: 25, what: "the command is empty".to_string(), fix: "name the program to run".to_string() };
    assert_eq!(
        to_problem("crates/x/jin.toml", &LineIndex::new(text), e),
        Problem {
            file: "crates/x/jin.toml".to_string(),
            line: 3,
            col: 7,
            what: "the command is empty".to_string(),
            fix: "name the program to run".to_string(),
        }
    );
}

#[test]
fn an_error_at_the_start_of_the_file_is_line_one_column_one() {
    let e = ValueError { at: 0, what: "w".to_string(), fix: "f".to_string() };
    let p = to_problem("jin.toml", &LineIndex::new("x = 1\n"), e);
    assert_eq!((p.line, p.col), (1, 1));
}
