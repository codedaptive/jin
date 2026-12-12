use checks::Check;

use super::command_input::CommandInput;

pub(crate) fn command_cover(check: &Check, inputs: &[CommandInput]) -> Check {
    let mut cover = check.clone();
    for input in inputs {
        let CommandInput::Covered(path) = input else { continue };
        if !cover.also.contains(path) {
            cover.also.push(path.clone());
        }
    }
    cover
}
