use super::problem_from_checks::problem_from_checks;
use crate::report::Problem;

fn checks_problem(line: usize, col: usize) -> checks::Problem {
    checks::Problem {
        file: "crates/x/tensile.toml".into(),
        line,
        col,
        what: "the check has no run".into(),
        fix: "add run = ...".into(),
    }
}

#[test]
fn keeps_file_place_what_and_fix() {
    assert_eq!(
        problem_from_checks(&checks_problem(4, 7)),
        Problem {
            file: "crates/x/tensile.toml".into(),
            line: 4,
            col: 7,
            what: "the check has no run".into(),
            fix: "add run = ...".into(),
        }
    );
}

#[test]
fn a_place_past_u32_saturates() {
    let p = problem_from_checks(&checks_problem(usize::MAX, 4_294_967_296));
    assert_eq!((p.line, p.col), (4_294_967_295, 4_294_967_295));
}

#[test]
fn the_largest_u32_place_is_kept() {
    let p = problem_from_checks(&checks_problem(4_294_967_295, 1));
    assert_eq!((p.line, p.col), (4_294_967_295, 1));
}
