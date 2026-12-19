use serde_json::Value;
use std::path::Path;

pub(super) fn key(message: &Value, top: &Path, target: &Path) -> String {
    let mut stable = message.clone();
    if let Some(fields) = stable.as_object_mut() {
        fields.remove("fresh");
    }
    let mut text = stable.to_string();
    for (folder, label) in [(target, "$TARGET"), (top, "$TOP")] {
        let canonical = folder.canonicalize().ok();
        for path in std::iter::once(folder).chain(canonical.as_deref().filter(|p| *p != folder)) {
            let quoted = Value::from(path.to_string_lossy().as_ref()).to_string();
            let prefix = &quoted[1..quoted.len() - 1];
            for end in ["/", "#", "\"", "\\\\"] {
                text = text.replace(&format!("{prefix}{end}"), &format!("{label}{end}"));
            }
        }
    }
    format!("{}linked-unit:{text}", cjin_store::CARGO_EVIDENCE)
}

#[cfg(test)]
#[path = "key_tests.rs"]
mod tests;
