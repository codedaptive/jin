use crate::read_file::read_file;
use crate::{Check, CheckFile, Problem};

fn read(text: &str) -> (Vec<Check>, Vec<Problem>) {
    read_file(&CheckFile { path: "tensile.toml".to_string(), text: text.to_string() }, &|_| false)
}

fn problem(line: usize, col: usize, what: &str, fix: &str) -> Problem {
    Problem { file: "tensile.toml".to_string(), line, col, what: what.to_string(), fix: fix.to_string() }
}

fn ids(checks: &[Check]) -> Vec<&str> {
    checks.iter().map(|c| c.id.as_str()).collect()
}

#[test]
fn a_toml_syntax_error_is_one_problem_at_its_place_and_no_checks() {
    let (checks, problems) = read("[[check]]\nid = \"a\nrun = \"cargo test\"\n");
    assert_eq!(checks, Vec::new());
    assert_eq!(problems.len(), 1);
    assert_eq!((problems[0].file.as_str(), problems[0].line), ("tensile.toml", 2));
    assert_eq!(problems[0].fix, "fix the TOML syntax");
}

#[test]
fn an_unknown_top_level_key_is_a_problem_listing_check_and_signed() {
    let expected = problem(1, 1, "unknown field `name`", "remove it, or use one of: check, signed");
    assert_eq!(read("name = \"x\"\n"), (Vec::new(), vec![expected]));
}

#[test]
fn check_must_be_an_array_of_tables() {
    let what = "`check` is not an array of tables";
    let fix = "write each check as a [[check]] table";
    assert_eq!(read("check = \"x\"\n").1, vec![problem(1, 9, what, fix)]);
    assert_eq!(read("check = [1]\n").1, vec![problem(1, 10, what, fix)]);
}

#[test]
fn an_inline_array_of_tables_reads_as_checks() {
    let (checks, problems) = read("check = [{ id = \"a\", run = \"cargo test\" }]\n");
    assert_eq!((ids(&checks), problems), (vec!["a"], Vec::new()));
}

#[test]
fn a_missing_field_is_reported_at_the_check_table_header() {
    let (_, problems) = read("signed = true\n\n[[check]]\nrun = \"cargo test\"\n");
    assert_eq!(problems, vec![problem(3, 1, "the check has no id", "add id = ...")]);
}

#[test]
fn the_top_level_signed_is_inherited_by_checks_that_do_not_set_their_own() {
    let text = "signed = true\n\
        [[check]]\nid = \"a\"\nrun = \"cargo test\"\n\
        [[check]]\nid = \"b\"\nrun = \"cargo test\"\nsigned = false\n";
    let (checks, problems) = read(text);
    let signed: Vec<(&str, bool)> = checks.iter().map(|c| (c.id.as_str(), c.signed)).collect();
    assert_eq!((signed, problems), (vec![("a", true), ("b", false)], Vec::new()));
}

#[test]
fn a_top_level_signed_that_is_not_a_boolean_is_a_problem() {
    let expected = problem(1, 10, "`signed` is not true or false", "write signed = true or signed = false");
    assert_eq!(read("signed = \"yes\"\n").1, vec![expected]);
}

#[test]
fn key_order_whitespace_and_comments_do_not_change_the_check() {
    let plain = "[[check]]\n\
        id = \"a\"\n\
        run = \"cargo test -p store\"\n\
        level = \"unit\"\n\
        env = { B = \"2\", A = \"1\" }\n\
        covers = [\"src/\"]\n";
    let shuffled = "# the checks of this folder\n\
        [[check]]\n\
        id = \"a\"   # first, as in the other file, so its place is the same\n\
        # covers first this time\n\
        covers=[ \"src\" ]\n\
        \n\
        env.A = \"1\"\n\
        env.B='2'\n\
        level = 'unit'\n\
        run = [ \"cargo\", \"test\", \"-p\", \"store\" ]  # the same words as a list\n";
    let (first, first_problems) = read(plain);
    let (mut second, second_problems) = read(shuffled);
    assert_eq!((ids(&first), first_problems, second_problems), (vec!["a"], Vec::new(), Vec::new()));
    // The comment line moves the id down one line in the second file; everything else is equal.
    assert_eq!(second[0].line, 3);
    second[0].line = 2;
    assert_eq!(first, second);
}

#[test]
fn a_check_with_a_problem_is_dropped_and_the_others_kept_in_order() {
    let text = "[[check]]\nid = \"z\"\nrun = \"cargo test\"\n\
        [[check]]\nid = \"bad\"\nrun = \"cargo test\"\nkind = \"x\"\n\
        [[check]]\nid = \"a\"\nrun = \"cargo test\"\n";
    let (checks, problems) = read(text);
    let expected = problem(7, 8, "unknown kind `x`", "use one of: test, command, drive, measure, model");
    assert_eq!((ids(&checks), problems), (vec!["z", "a"], vec![expected]));
}
