use super::init_json::init_json;
use crate::seam::{CheckFileOutcome, InitOutcome};
use checks::Shape;

#[test]
fn init_json_is_one_object_in_key_order() {
    let cargo = CheckFileOutcome::Written {
        shapes: vec![Shape::CargoWorkspace],
        ids: vec!["core-unit".into(), "core-integration".into()],
    };
    let no_shape = CheckFileOutcome::NoShape { why: "no \"Cargo.toml\" here".into() };
    let rows = [
        (
            cargo,
            true,
            true,
            "{\"verb\":\"init\",\"check_file\":\"written\",\"shapes\":[\"cargo workspace\"],\
             \"checks\":[\"core-unit\",\"core-integration\"],\"why\":null,\"folder\":\"made\",\
             \"gitattributes\":\"added\",\"changed\":true,\"exit\":0,\
             \"next\":\"git add jin.toml validation/jin .gitattributes, then: ccjin checks\"}\n",
        ),
        (
            CheckFileOutcome::Kept { tracked: true },
            false,
            false,
            "{\"verb\":\"init\",\"check_file\":\"kept\",\"shapes\":[],\"checks\":[],\"why\":null,\
             \"folder\":\"there\",\"gitattributes\":\"there\",\"changed\":false,\"exit\":0,\"next\":\"ccjin checks\"}\n",
        ),
        (
            no_shape,
            true,
            false,
            "{\"verb\":\"init\",\"check_file\":\"no shape\",\"shapes\":[],\"checks\":[],\
             \"why\":\"no \\\"Cargo.toml\\\" here\",\"folder\":\"made\",\"gitattributes\":\"there\",\
             \"changed\":true,\"exit\":0,\"next\":\"write jin.toml by hand\"}\n",
        ),
    ];
    for (check_file, made_folder, added_line, expected) in rows {
        let outcome = InitOutcome { check_file, made_folder, added_line };
        assert_eq!(init_json(&outcome), expected, "{outcome:?}");
    }
}
