// codechi:test zut
use std::collections::VecDeque;

use crate::term_rounds::term_rounds;

struct Case {
    name: &'static str,
    first: Vec<u32>,
    reads: Vec<Vec<u32>>,
    alive: Vec<bool>,
    waits: Vec<bool>,
    termed: Vec<u32>,
    reads_made: usize,
}

#[test]
fn term_rounds_terms_every_member_a_later_read_finds() {
    let cases = [
        Case {
            name: "a member the first read missed is termed on the read after it",
            first: vec![100],
            reads: vec![vec![200], vec![]],
            alive: vec![true, false],
            waits: vec![true],
            termed: vec![100, 200],
            reads_made: 2,
        },
        Case {
            name: "a member forked during the grace is termed once",
            first: vec![100, 300],
            reads: vec![vec![300], vec![300, 400], vec![400]],
            alive: vec![true, true, false],
            waits: vec![true, true],
            termed: vec![100, 300, 400],
            reads_made: 3,
        },
        Case {
            name: "nothing alive after the second read ends the rounds",
            first: vec![100],
            reads: vec![vec![]],
            alive: vec![false],
            waits: vec![],
            termed: vec![100],
            reads_made: 1,
        },
        Case {
            name: "the end of the grace ends the rounds",
            first: vec![100],
            reads: vec![vec![200]],
            alive: vec![true],
            waits: vec![false],
            termed: vec![100, 200],
            reads_made: 1,
        },
    ];
    for case in cases {
        let mut reads: VecDeque<Vec<u32>> = case.reads.into();
        let mut alive: VecDeque<bool> = case.alive.into();
        let mut waits: VecDeque<bool> = case.waits.into();
        let mut made = 0;
        let mut termed = Vec::new();
        term_rounds(
            case.first,
            &mut || {
                made += 1;
                reads.pop_front().expect("a read past the scripted ones")
            },
            &mut |pids| termed.extend_from_slice(pids),
            &mut |_| alive.pop_front().expect("an alive check past the scripted ones"),
            &mut || waits.pop_front().expect("a wait past the scripted ones"),
        );
        assert_eq!(termed, case.termed, "{}: termed", case.name);
        assert_eq!(made, case.reads_made, "{}: reads", case.name);
    }
}
