use crate::command_line::command_line;

#[test]
fn command_line_joins_program_and_args_with_spaces() {
    for (args, expected) in [
        (vec!["a", "b"], "prog a b"),
        (vec![], "prog"),
        (vec!["a b", "c"], "prog a b c"),
    ] {
        let mut cmd = procio::Cmd::new("prog");
        cmd.args = args.into_iter().map(Into::into).collect();
        assert_eq!(command_line(&cmd), expected);
    }
}
