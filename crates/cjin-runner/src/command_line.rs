pub(crate) fn command_line(cmd: &procio::Cmd) -> String {
    std::iter::once(&cmd.program).chain(&cmd.args)
        .map(|part| part.to_string_lossy().into_owned()).collect::<Vec<_>>().join(" ")
}
