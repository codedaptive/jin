use std::path::Path;

use checks::Check;
use receipts::CoverEntry;

use super::command_input::CommandInput;
use super::normalise;
use super::input_state_at::input_state_at;
use super::{command_cover, command_input_words, outside_state, path_is_dir, CommandInputs, OutsideState};

pub fn command_inputs(check: &Check, repo_root: &Path, entries: &[CoverEntry]) -> Result<CommandInputs, String> {
    let inputs = command_input_words(check, repo_root, entries, &path_is_dir);
    let cover = command_cover(check, &inputs);
    let mut outside = outside_state(check, repo_root)?;
    let declared: Vec<_> = check.outside.iter().map(|path| normalise(&repo_root.join(path))).collect();
    for input in inputs {
        let CommandInput::Outside { entry, full } = input else { continue };
        if declared.contains(&full) {
            continue;
        }
        let state = input_state_at(&entry, &full, repo_root).map_err(|err| format!("could not read {entry}: {err}"))?;
        outside.push(OutsideState { entry, state });
    }
    Ok(CommandInputs { cover, outside })
}
