use crate::{kind_word, Kind};

#[test]
fn each_kind_has_its_check_file_word() {
    let cases = [
        (Kind::Test, "test"),
        (Kind::Command, "command"),
        (Kind::Drive, "drive"),
        (Kind::Measure, "measure"),
        (Kind::Model, "model"),
    ];
    for (kind, word) in cases {
        assert_eq!(kind_word(kind), word, "{kind:?}");
    }
}
