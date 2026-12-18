// codechi:test zut
use super::bound_message;

#[test]
fn bounds_the_display_suffix_by_lines_and_bytes() {
    let fifty = format!("{}end", "y\r\n".repeat(49));
    let wide = "x".repeat(4000);
    let aligned = format!("{}\n{}", "d".repeat(16000), "e".repeat(383));
    for (name, input, notice, shown) in [
        ("short", "a\r\nb".into(), "", "a\r\nb".into()),
        ("50 lines", fifty.clone(), "", fifty.clone()),
        ("16 KiB", "z".repeat(16384), "", "z".repeat(16384)),
        ("16 KiB at line start", format!("{}\n{aligned}", "c".repeat(1000)),
         "1 earlier line (1,001 bytes) not shown\n", aligned),
        ("120 lines", format!("{}{fifty}", "x\n".repeat(70)),
         "70 earlier lines (140 bytes) not shown\n", fifty.clone()),
        ("whole lines", [wide.as_str(); 10].join("\n"),
         "6 earlier lines (24,006 bytes) not shown\n", [wide.as_str(); 4].join("\n")),
        ("UTF-8", format!("{}!", "é".repeat(8193)),
         "0 earlier lines (4 bytes) not shown\n", format!("{}!", "é".repeat(8191))),
        ("thousands", format!("{}{fifty}", "x\n".repeat(1234)),
         "1,234 earlier lines (2,468 bytes) not shown\n", fifty.clone()),
        ("single line", format!("x\r\n{fifty}"), "1 earlier line (3 bytes) not shown\n", fifty),
        ("single byte", "x".repeat(16385), "0 earlier lines (1 byte) not shown\n", "x".repeat(16384)),
    ] {
        assert_eq!(bound_message(&input), format!("{notice}{shown}"), "{name}");
    }
}
