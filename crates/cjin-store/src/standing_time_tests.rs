// codechi:test zut
use super::standing_time;
use crate::RecordTime::{At, Unreadable};

#[test]
fn newest_standing_observation() {
    for (records, expected) in [
        (vec![], None),
        (vec![(At(3), true)], None),
        (vec![(At(1), false), (At(3), true)], Some(At(1))),
        (vec![(Unreadable, false), (At(3), false)], Some(Unreadable)),
        (vec![(At(2), false), (At(3), false), (At(1), false)], Some(At(3))),
    ] {
        assert_eq!(standing_time(records.iter().copied()), expected, "{records:?}");
    }
}
