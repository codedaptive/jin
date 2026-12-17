//! Which file of a test target declares a listed test. `swift test list` names a test (`Module.Class/test`,
//! `Module.function()`, `Module.Suite/function()`) but not its file, and Jin never reads source code to find it (ruling
//! 58): Ting says where the function or method is declared.
use cjin_cases::path_within;
use cjin_ting::{Declaration, Ting};

/// The type a test `id` of module `module` sits in (the innermost, for nested suites), if any, and the name of its
/// function or method without its parameter list.
pub fn owner_and_name(module: &str, id: &str) -> Option<(Option<String>, String)> {
    let rest = id.strip_prefix(module)?.strip_prefix('.')?;
    let (owner, function) = match rest.rsplit_once('/') {
        Some((owner, function)) => (Some(owner.rsplit(['/', '.']).next().unwrap_or(owner).to_string()), function),
        None => (None, rest),
    };
    Some((owner, function.split('(').next().unwrap_or(function).to_string()))
}

/// The one file under `folder` (a test target's folder) that Ting says declares the test `id` of module `module`:
/// a method of its type (an extension's included) or a free function. Err naming the test when Ting cannot answer,
/// places it nowhere there or in more than one file: the listing is then incomplete (ruling 58).
pub fn place(ting: &dyn Ting, module: &str, id: &str, folder: &str) -> Result<String, String> {
    let name = owner_and_name(module, id).map(|(_, name)| name).unwrap_or_default();
    let found = ting.declared(&name).map_err(|e| refusal(module, id, e.to_string()))?;
    place_among(&found, module, id, folder)
}

/// `place`, from `found`: what Ting declares under the test's function or method name (asked for many tests at once).
pub fn place_among(found: &[Declaration], module: &str, id: &str, folder: &str) -> Result<String, String> {
    let (owner, _) = owner_and_name(module, id).ok_or_else(|| refusal(module, id, format!("the id does not start with {module}")))?;
    let mut files: Vec<String> = found.iter().filter(|d| path_within(folder, &d.path)).filter(|d| match &owner {
        Some(owner) => d.qualified.rsplit_once("::").is_some_and(|(of, _)| of.rsplit("::").next() == Some(owner.as_str())),
        None => !d.qualified.contains("::"),
    }).map(|d| d.path.clone()).collect();
    files.sort();
    files.dedup();
    match files.as_slice() {
        [one] => Ok(one.clone()),
        [] => Err(refusal(module, id, format!("Ting places no declaration of it in {folder}"))),
        many => Err(refusal(module, id, format!("Ting places it in {} files of {folder} ({})", many.len(), many.join(", ")))),
    }
}

/// Why the test `id` of `module` cannot be placed, and the fix.
fn refusal(module: &str, id: &str, why: String) -> String {
    format!(
        "{id}: {why}; Jin asks Ting where a test is declared and does not read source code to find it, so the listing of \
         {module} is incomplete. Run ccting sync, then list again."
    )
}
