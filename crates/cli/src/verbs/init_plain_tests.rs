use super::init_plain::init_plain;
use crate::seam::{CheckFileOutcome, GitattributesLine::{Added, Replaced, There}, InitOutcome};
use checks::Shape;

#[test]
fn init_plain_says_what_init_did_line_by_line() {
    let cargo = CheckFileOutcome::Written {
        shapes: vec![Shape::CargoWorkspace, Shape::Pytest],
        ids: vec!["core-unit".into(), "core-integration".into(), "pytest".into()],
        notes: Vec::new(),
    };
    let noted = CheckFileOutcome::Written {
        shapes: vec![Shape::Pytest],
        ids: vec!["pytest".into()],
        notes: vec!["pytest read ../shared/conftest.py, which also cannot hold".into(), "pytest is drafted".into()],
    };
    let no_shape = CheckFileOutcome::NoShape { why: "no Cargo.toml at the top of the repository".into() };
    let rows = [
        (
            noted,
            false,
            There,
            false,
            "wrote jin.toml (pytest): pytest\n  \
             note: pytest read ../shared/conftest.py, which also cannot hold\n  \
             note: pytest is drafted\n\
             validation/jin/ is there already\n\
             .gitattributes has validation/jin/** -diff merge=binary already\n\
             next: git add jin.toml, then: ccjin checks\n",
        ),
        (
            cargo,
            true,
            Added,
            false,
            "wrote jin.toml (cargo workspace, pytest): core-unit, core-integration, pytest\n\
             made validation/jin/\n\
             added validation/jin/** -diff merge=binary to .gitattributes\n\
             next: git add jin.toml validation/jin .gitattributes, then: ccjin checks\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            There,
            false,
            "jin.toml is there already: not changed\n\
             validation/jin/ is there already\n\
             .gitattributes has validation/jin/** -diff merge=binary already\n\
             nothing changed\n\
             next: ccjin checks\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            Replaced,
            false,
            "jin.toml is there already: not changed\n\
             validation/jin/ is there already\n\
             replaced validation/jin/** -diff with validation/jin/** -diff merge=binary in .gitattributes\n\
             next: git add .gitattributes, then: ccjin checks\n",
        ),
        (
            no_shape,
            false,
            There,
            false,
            "wrote no jin.toml: no Cargo.toml at the top of the repository\n\
             validation/jin/ is there already\n\
             .gitattributes has validation/jin/** -diff merge=binary already\n\
             nothing changed\n\
             next: write jin.toml by hand\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            There,
            true,
            "jin.toml is there already: not changed\n\
             validation/jin/ is there already\n\
             .gitattributes has validation/jin/** -diff merge=binary already\n\
             added validation/jin/**/runs.log merge=union to .gitattributes\n\
             next: git add .gitattributes, then: ccjin checks\n",
        ),
    ];
    for (check_file, made_folder, gitattributes, run_log_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, gitattributes, run_log_line, ran_in: String::new() };
        assert_eq!(init_plain(&outcome), expected, "{outcome:?}");
    }
}
