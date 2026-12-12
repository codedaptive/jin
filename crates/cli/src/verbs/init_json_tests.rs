use super::init_json::init_json;
use crate::seam::{CheckFileOutcome, GitattributesLine::{Added, Replaced, There}, InitOutcome};
use checks::Shape;

#[test]
fn init_json_is_one_object_in_key_order() {
    let cargo = CheckFileOutcome::Written {
        shapes: vec![Shape::CargoWorkspace],
        ids: vec!["core-unit".into(), "core-integration".into()],
        notes: Vec::new(),
    };
    let noted = CheckFileOutcome::Written {
        shapes: vec![Shape::Pytest],
        ids: vec!["pytest".into()],
        notes: vec!["pytest read ../conftest.py".into(), "pytest is \"drafted\"".into()],
    };
    let no_shape = CheckFileOutcome::NoShape { why: "no \"Cargo.toml\" here".into() };
    let rows = [
        (
            noted,
            false,
            There,
            false,
            "{\"verb\":\"init\",\"check_file\":\"written\",\"shapes\":[\"pytest\"],\"checks\":[\"pytest\"],\
             \"notes\":[\"pytest read ../conftest.py\",\"pytest is \\\"drafted\\\"\"],\"why\":null,\
             \"folder\":\"there\",\"gitattributes\":\"there\",\"run_log_line\":false,\"changed\":true,\"exit\":0,\
             \"next\":\"git add jin.toml, then: ccjin checks\"}\n",
        ),
        (
            cargo,
            true,
            Added,
            false,
            "{\"verb\":\"init\",\"check_file\":\"written\",\"shapes\":[\"cargo workspace\"],\
             \"checks\":[\"core-unit\",\"core-integration\"],\"notes\":[],\"why\":null,\"folder\":\"made\",\
             \"gitattributes\":\"added\",\"run_log_line\":false,\"changed\":true,\"exit\":0,\
             \"next\":\"git add jin.toml validation/jin .gitattributes, then: ccjin checks\"}\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            There,
            false,
            "{\"verb\":\"init\",\"check_file\":\"kept\",\"shapes\":[],\"checks\":[],\"notes\":[],\"why\":null,\
             \"folder\":\"there\",\"gitattributes\":\"there\",\"run_log_line\":false,\"changed\":false,\"exit\":0,\"next\":\"ccjin checks\"}\n",
        ),
        (
            no_shape,
            true,
            Replaced,
            false,
            "{\"verb\":\"init\",\"check_file\":\"no shape\",\"shapes\":[],\"checks\":[],\"notes\":[],\
             \"why\":\"no \\\"Cargo.toml\\\" here\",\"folder\":\"made\",\"gitattributes\":\"replaced\",\
             \"run_log_line\":false,\"changed\":true,\"exit\":0,\"next\":\"write jin.toml by hand\"}\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            There,
            true,
            "{\"verb\":\"init\",\"check_file\":\"kept\",\"shapes\":[],\"checks\":[],\"notes\":[],\"why\":null,\
             \"folder\":\"there\",\"gitattributes\":\"there\",\"run_log_line\":true,\"changed\":true,\"exit\":0,\
             \"next\":\"git add .gitattributes, then: ccjin checks\"}\n",
        ),
    ];
    for (check_file, made_folder, gitattributes, run_log_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, gitattributes, run_log_line, ran_in: String::new() };
        assert_eq!(init_json(&outcome), expected, "{outcome:?}");
    }
}
