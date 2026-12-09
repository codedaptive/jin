//! init_json: `ccjin init`'s JSON answer.
use super::{init_changed::init_changed, init_next::init_next, shape_word::shape_word};
use crate::json::{json_text, JsonValue};
use crate::seam::{CheckFileOutcome, GitattributesLine, InitOutcome};

/// One line: the object `verb`, `check_file` ("written", "kept" or "no shape"), `shapes`, `checks`, `notes` (init's
/// notes on the checks it wrote, empty unless written), `why` (null unless no shape), `folder` ("made" or "there"),
/// `gitattributes` ("added", "replaced" or "there"), `changed`, `exit` (0) and `next`, in that order.
pub(crate) fn init_json(outcome: &InitOutcome) -> String {
    let text = |s: &str| JsonValue::Str(s.to_string());
    let (check_file, shapes, checks, notes, why) = match &outcome.check_file {
        CheckFileOutcome::Written { shapes, ids, notes } => (
            "written",
            shapes.iter().map(|shape| text(shape_word(*shape))).collect(),
            ids.iter().map(|id| text(id)).collect(),
            notes.iter().map(|note| text(note)).collect(),
            JsonValue::Null,
        ),
        CheckFileOutcome::Kept { .. } => ("kept", Vec::new(), Vec::new(), Vec::new(), JsonValue::Null),
        CheckFileOutcome::NoShape { why } => ("no shape", Vec::new(), Vec::new(), Vec::new(), text(why)),
    };
    let gitattributes = match outcome.gitattributes {
        GitattributesLine::Added => "added",
        GitattributesLine::Replaced => "replaced",
        GitattributesLine::There => "there",
    };
    let object = JsonValue::Obj(vec![
        ("verb".to_string(), text("init")),
        ("check_file".to_string(), text(check_file)),
        ("shapes".to_string(), JsonValue::Arr(shapes)),
        ("checks".to_string(), JsonValue::Arr(checks)),
        ("notes".to_string(), JsonValue::Arr(notes)),
        ("why".to_string(), why),
        ("folder".to_string(), text(if outcome.made_folder { "made" } else { "there" })),
        ("gitattributes".to_string(), text(gitattributes)),
        ("changed".to_string(), JsonValue::Bool(!init_changed(outcome).is_empty())),
        ("exit".to_string(), JsonValue::Int(0)),
        ("next".to_string(), text(&init_next(outcome))),
    ]);
    format!("{}\n", json_text(&object))
}
