// codechi:test zut
use super::held_open_said::held_open_said;
use std::cell::Cell;

#[test]
fn held_open_said_says_the_held_line_once() {
    const LINE: &str = "sh exited with its output held open by a process it left; what came later was not read";
    for (holds, exit, expected_output, expected_code) in [
        (1, 0, "sh exited with its output held open by a process it left; what came later was not read\n", 0),
        (0, 3, "", 3),
        (2, 1, "sh exited with its output held open by a process it left; what came later was not read\n", 1),
    ] {
        let held = Cell::new(0);
        let mut said = Vec::new();
        let code = held_open_said(
            || {
                for _ in 0..holds {
                    held.set(held.get() + 1);
                }
                exit
            },
            || (held.take() > 0).then(|| LINE.to_owned()),
            &mut said,
        );
        assert_eq!(said, expected_output.as_bytes(), "holds={holds}");
        assert_eq!(code, expected_code, "holds={holds}");
    }
}
