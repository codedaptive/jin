use std::io::Cursor;

use super::log_part_chunked;

const EMPTY: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";
const ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
const EURO: &str = "b6ae57e2d47e1916f1bfb170a09cc5cb5af1a63f8006faeb097cdd297d204541";
const EMOJI: &str = "d506f8eb09b320da26e02670fb6ce1685d67541cb373a98c00adbffadef794f4";
const MIXED: &str = "58d1857cae32cadac52fdee91bf85961c02ff319850a6086cc97e98efb77b259";
const MIXED_BYTES: &[u8] = b"h\xC3\xA9llo \xE2\x82\xAC\xFF\xF0\x9F\x98\x80!\xE2\x82";

#[test]
fn log_part_chunked_counts_and_hashes_as_whole_bytes_do_and_sinks_every_byte_once() {
    // (case, bytes, chunk, chars, hash)
    let rows: &[(&str, &[u8], usize, u64, &str)] = &[
        ("empty", b"", 4, 0, EMPTY),
        ("ascii in two reads", b"abc", 2, 3, ABC),
        ("ascii in one read", b"abc", 64, 3, ABC),
        ("euro, a read per byte", b"a\xE2\x82\xACb", 1, 3, EURO),
        ("euro split after its byte 1", b"a\xE2\x82\xACb", 2, 3, EURO),
        ("euro split after its byte 2", b"a\xE2\x82\xACb", 3, 3, EURO),
        ("4-byte, a read per byte", b"x\xF0\x9F\x98\x80y", 1, 3, EMOJI),
        ("4-byte split after its byte 1", b"x\xF0\x9F\x98\x80y", 2, 3, EMOJI),
        ("4-byte split after its byte 2", b"x\xF0\x9F\x98\x80y", 3, 3, EMOJI),
        ("4-byte split after its byte 3", b"x\xF0\x9F\x98\x80y", 4, 3, EMOJI),
        (
            "lone 0xFF",
            b"a\xFFb",
            1,
            3,
            "01ce0241d2a0e71a4fecd5a8d71157fe2787197732fc15d889cbcf36c38e3c68",
        ),
        (
            "lone continuation bytes",
            b"\x80\x80",
            1,
            2,
            "af472cf2977dbfccc45851e12525627fc9ecc03f274f108a865b18a672f38ba6",
        ),
        (
            "F0 9F 41, a read per byte",
            b"\xF0\x9FA",
            1,
            2,
            "7083387d8146ddfb3b219a0b542865174e303e1ba39806d63089dcf498216f3a",
        ),
        (
            "F0 9F 41 in one read",
            b"\xF0\x9FA",
            8,
            2,
            "7083387d8146ddfb3b219a0b542865174e303e1ba39806d63089dcf498216f3a",
        ),
        (
            "incomplete prefix at EOF, a read per byte",
            b"a\xE2\x82",
            1,
            2,
            "e4115755b1fbfccd2501725d68fd7fdf75e1acde4e7f10fad048fa149774e975",
        ),
        (
            "incomplete prefix at EOF in one read",
            b"a\xE2\x82",
            8,
            2,
            "e4115755b1fbfccd2501725d68fd7fdf75e1acde4e7f10fad048fa149774e975",
        ),
        (
            "carried prefix then an invalid byte",
            b"\xE2\xFF",
            1,
            2,
            "9b41f89d422d3aa5ad0392b1e1c0390dc4aa66207026df335f1a9277fa56b604",
        ),
        ("mixed text, a read per byte", MIXED_BYTES, 1, 11, MIXED),
        ("mixed text, reads of 5", MIXED_BYTES, 5, 11, MIXED),
    ];
    for &(case, bytes, chunk, chars, hash) in rows {
        let mut sink = Vec::new();
        let part =
            log_part_chunked(&mut Cursor::new(bytes), chunk, &mut sink).unwrap_or_else(|error| panic!("{case}: {error}"));
        assert_eq!(sink, bytes, "{case}: the sink holds every byte read, once and in order");
        assert_eq!(part.chars, chars, "{case}: chars");
        assert_eq!(part.hash, hash, "{case}: hash");
        assert_eq!(part.chars, String::from_utf8_lossy(bytes).chars().count() as u64, "{case}: chars as lossy");
        assert_eq!(part.hash, crate::sha256_hex(bytes), "{case}: hash as sha256_hex");
    }
}
