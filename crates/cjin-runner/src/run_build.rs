use std::process::Command;

pub fn run_build(command: &mut Command) -> Result<String, String> {
    let what = std::iter::once(command.get_program()).chain(command.get_args())
        .map(|part| part.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ");
    crate::run_bounded(command).map_err(|e| format!("4:{e}"))?.build_output(&what)
}
