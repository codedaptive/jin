// codechi:test zut
use super::{Invocation, State};

fn saved(starts: &[Option<(i64, u32)>]) -> Vec<(i64, u32, i64)> {
    let mut state = State::default();
    for start in starts {
        super::save_invocation(&mut state, &Invocation {
            caller: "caller", kind: "prove", reason: "", picked: 0, answered: 0, ran: 0, refused: 0, seconds: 0,
        }, *start);
    }
    state.invocations.iter().map(|row| row.0).collect()
}

#[test]
fn save_invocation_orders_tagged_rows_by_start_then_pid_then_record() {
    for (name, starts, expected) in [
        ("a tagged save keys its start, pid and record", vec![Some((5, 7))], vec![(5, 7, 1)]),
        (
            "saves at one start order by pid, then by record",
            vec![Some((5, 9)), Some((5, 7)), Some((5, 7))],
            vec![(5, 7, 2), (5, 7, 3), (5, 9, 1)],
        ),
        (
            "an earlier start lands before later rows",
            vec![Some((5, 7)), Some((6, 7)), Some((4, 9))],
            vec![(4, 9, 3), (5, 7, 1), (6, 7, 2)],
        ),
    ] {
        assert_eq!(saved(&starts), expected, "{name}");
    }
}

#[test]
fn save_invocation_keys_an_untagged_save_by_this_process_and_its_record() {
    let keys: Vec<_> = saved(&[Some((5, 7)), None]).into_iter().map(|(_, pid, seq)| (pid, seq)).collect();
    assert_eq!(keys, [(7, 1), (std::process::id(), 2)]);
}
