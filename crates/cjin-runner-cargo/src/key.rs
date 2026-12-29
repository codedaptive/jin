use serde_json::Value;
use std::path::Path;

pub(super) fn key(message: &Value, top: &Path, target: &Path) -> Result<String, String> {
    let mut stable = message.clone();
    if let Some(fields) = stable.as_object_mut() {
        fields.remove("fresh");
    }
    for path in ["manifest_path", "executable"] {
        if let Some(field) = stable.get_mut(path) {
            plain_field(field);
        }
    }
    if let Some(field) = stable.pointer_mut("/target/src_path") {
        plain_field(field);
    }
    if let Some(files) = stable.get_mut("filenames").and_then(Value::as_array_mut) {
        files.iter_mut().for_each(plain_field);
    }
    let mut text = stable.to_string();
    for (folder, label) in [(target, "$TARGET"), (top, "$TOP")] {
        let mut forms = [plain_path::plain(folder), crate::cargo_path(folder, plain_path::canonical)?];
        forms.sort_by_key(|form| std::cmp::Reverse(form.as_os_str().len()));
        for path in &forms {
            let quoted = Value::from(path.to_string_lossy().as_ref()).to_string();
            let prefix = &quoted[1..quoted.len() - 1];
            for end in ["/", "#", "\"", "\\\\"] {
                text = text.replace(&format!("{prefix}{end}"), &format!("{label}{end}"));
            }
        }
    }
    Ok(format!("{}linked-unit:{text}", cjin_store::CARGO_EVIDENCE))
}

fn plain_field(field: &mut Value) {
    if let Value::String(path) = field {
        *path = plain_path::plain(Path::new(path.as_str())).to_string_lossy().into_owned();
    }
}

#[cfg(test)]
#[path = "key_tests.rs"]
mod tests;
