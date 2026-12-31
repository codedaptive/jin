// codechi:test zut
use super::show_result::show_result;

#[test]
fn show_result_takes_one_result_id_and_refuses_a_flag_or_a_second_word() {
    let refused = |word: &str| Err(format!("4:show does not take {word}.\ntool fault: usage; slower path: cjin show --help"));
    for (args, expected) in [
        (&[][..], Ok((None, false))),
        (&["18f2c3a0b1c2d3e4-f04a-0"], Ok((Some("18f2c3a0b1c2d3e4-f04a-0"), false))),
        (&["--gaps"], refused("--gaps")),
        (&["x", "y"], refused("y")),
        (&["-x", "y"], refused("-x")),
        (&["id", "--json"], Ok((Some("id"), true))),
        (&["--json", "id"], Ok((Some("id"), true))),
        (&["--json"], refused("--json")),
        (&["id", "--json", "--json"], refused("--json")),
    ] {
        let args: Vec<String> = args.iter().map(|arg| arg.to_string()).collect();
        assert_eq!(show_result(&args), expected, "{args:?}");
    }
}
