// codechi:test zut
use super::held_open_said::held_open_said;
use std::cell::Cell;

#[test]
fn held_open_said_says_the_held_line_once() {
    const LINE: &str = "sh exited with its output held open by a process it left; what came later was not read";
    for (holds, exit, expected_lines, expected_code) in [
        (1, 0, vec![LINE], 0),
        (0, 3, vec![], 3),
        (2, 1, vec![LINE], 1),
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
            &mut |line| said.push(line.to_owned()),
        );
        assert_eq!(said, expected_lines, "holds={holds}");
        assert_eq!(code, expected_code, "holds={holds}");
    }
}
