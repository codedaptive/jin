use super::init_plain::init_plain;
use crate::seam::{CheckFileOutcome, InitOutcome};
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
            false,
            "wrote jin.toml (pytest): pytest\n  \
             note: pytest read ../shared/conftest.py, which also cannot hold\n  \
             note: pytest is drafted\n\
             validation/jin/ is there already\n\
             .gitattributes has validation/jin/** -diff already\n\
             next: git add jin.toml, then: ccjin checks\n",
        ),
        (
            cargo,
            true,
            true,
            "wrote jin.toml (cargo workspace, pytest): core-unit, core-integration, pytest\n\
             made validation/jin/\n\
             added validation/jin/** -diff to .gitattributes\n\
             next: git add jin.toml validation/jin .gitattributes, then: ccjin checks\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            false,
            "jin.toml is there already: not changed\n\
             validation/jin/ is there already\n\
             .gitattributes has validation/jin/** -diff already\n\
             nothing changed\n\
             next: ccjin checks\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            true,
            "jin.toml is there already: not changed\n\
             validation/jin/ is there already\n\
             added validation/jin/** -diff to .gitattributes\n\
             next: git add .gitattributes, then: ccjin checks\n",
        ),
        (
            no_shape,
            false,
            false,
            "wrote no jin.toml: no Cargo.toml at the top of the repository\n\
             validation/jin/ is there already\n\
             .gitattributes has validation/jin/** -diff already\n\
             nothing changed\n\
             next: write jin.toml by hand\n",
        ),
    ];
    for (check_file, made_folder, added_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, added_line };
        assert_eq!(init_plain(&outcome), expected, "{outcome:?}");
    }
}
