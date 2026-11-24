//! Expected orders are the fork's entry sort (4fdda779 src/extensions/host/fresh/checkpoint.ts:220): JS `<` on the
//! names decoded with `Buffer.toString('utf8')`, ties by `Buffer.compare`. Each was printed by node 26.

use crate::fork_path_order::fork_path_order;
use std::cmp::Ordering;

#[test]
fn utf16_order_puts_an_astral_character_before_a_high_bmp_one() {
    // node: "｡" < "\u{10000}" is false, "\u{10000}" < "｡" is true; UTF-8 bytes (efbda1, f0908080) would
    // put U+FF61 first.
    assert_eq!(fork_path_order("\u{FF61}".as_bytes(), "\u{10000}".as_bytes()), Ordering::Greater);
    assert_eq!(fork_path_order("\u{10000}".as_bytes(), "\u{FF61}".as_bytes()), Ordering::Less);
}

#[test]
fn invalid_names_that_decode_alike_order_by_their_bytes() {
    // node: both decode to "a�"; Buffer.compare([0x61,0xff], [0x61,0xfe]) is 1.
    assert_eq!(fork_path_order(b"a\xff", b"a\xfe"), Ordering::Greater);
    assert_eq!(fork_path_order(b"a\xfe", b"a\xff"), Ordering::Less);
}

#[test]
fn an_invalid_name_and_a_real_replacement_character_tie_then_order_by_bytes() {
    // node: Buffer.from([0x61,0xff]).toString('utf8') === "a�"; Buffer.compare with "a�"'s bytes is 1.
    assert_eq!(fork_path_order(b"a\xff", "a\u{FFFD}".as_bytes()), Ordering::Greater);
}

#[test]
fn equal_names_are_equal() {
    assert_eq!(fork_path_order(b"x.ts", b"x.ts"), Ordering::Equal);
    assert_eq!(fork_path_order(b"a\xff", b"a\xff"), Ordering::Equal);
}

#[test]
fn plain_ascii_orders_by_code_unit() {
    assert_eq!(fork_path_order(b"a.ts", b"b.ts"), Ordering::Less);
    assert_eq!(fork_path_order(b"B", b"a"), Ordering::Less);
    assert_eq!(fork_path_order(b"a", b"a.ts"), Ordering::Less);
}

#[test]
fn sorting_by_it_gives_the_fork_order() {
    let mut names: Vec<Vec<u8>> = vec![
        "\u{FF61}.ts".as_bytes().to_vec(),
        "\u{10000}.ts".as_bytes().to_vec(),
        b"a\xff".to_vec(),
        b"a\xfe".to_vec(),
        b"b.ts".to_vec(),
        b"a.ts".to_vec(),
    ];
    names.sort_by(|a, b| fork_path_order(a, b));
    // node's sort of the same Buffers, as hex: 612e7473, 61fe, 61ff, 622e7473, f09080802e7473, efbda12e7473.
    let expected: Vec<Vec<u8>> = vec![
        b"a.ts".to_vec(),
        b"a\xfe".to_vec(),
        b"a\xff".to_vec(),
        b"b.ts".to_vec(),
        b"\xf0\x90\x80\x80.ts".to_vec(),
        b"\xef\xbd\xa1.ts".to_vec(),
    ];
    assert_eq!(names, expected);
}
