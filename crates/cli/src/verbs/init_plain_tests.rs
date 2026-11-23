use super::init_plain::init_plain;
use crate::seam::{CheckFileOutcome, InitOutcome};
use checks::Shape;

#[test]
fn init_plain_says_what_init_did_line_by_line() {
    let cargo = CheckFileOutcome::Written {
        shapes: vec![Shape::CargoWorkspace, Shape::Pytest],
        ids: vec!["core-unit".into(), "core-integration".into(), "pytest".into()],
    };
    let no_shape = CheckFileOutcome::NoShape { why: "no Cargo.toml at the top of the repository".into() };
    let rows = [
        (
            cargo,
            true,
            true,
            "wrote tensile.toml (cargo workspace, pytest): core-unit, core-integration, pytest\n\
             made validation/tensile/\n\
             added validation/tensile/** -diff to .gitattributes\n\
             next: git add tensile.toml validation/tensile .gitattributes, then: tn checks\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            false,
            "tensile.toml is there already: not changed\n\
             validation/tensile/ is there already\n\
             .gitattributes has validation/tensile/** -diff already\n\
             nothing changed\n\
             next: tn checks\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            true,
            "tensile.toml is there already: not changed\n\
             validation/tensile/ is there already\n\
             added validation/tensile/** -diff to .gitattributes\n\
             next: git add .gitattributes, then: tn checks\n",
        ),
        (
            no_shape,
            false,
            false,
            "wrote no tensile.toml: no Cargo.toml at the top of the repository\n\
             validation/tensile/ is there already\n\
             .gitattributes has validation/tensile/** -diff already\n\
             nothing changed\n\
             next: write tensile.toml by hand\n",
        ),
    ];
    for (check_file, made_folder, added_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, added_line };
        assert_eq!(init_plain(&outcome), expected, "{outcome:?}");
    }
}
