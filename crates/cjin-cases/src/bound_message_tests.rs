// codechi:test zut
use crate::bound_message;

#[test]
fn bound_message_rows() {
    let bounded = "10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    let rows = [
        ("short", "a\nb".to_string(), "a\nb"),
        ("sixty lines", (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n"), bounded),
        ("already bounded", bounded.to_string(), bounded),
    ];
    let mut failures = Vec::new();
    for (name, input, expected) in rows {
        let actual = bound_message(&input);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    for n in 1..=200 {
        let input = (1..=n).map(|k| format!("x{k}")).collect::<Vec<_>>().join("\n");
        let once = bound_message(&input);
        if bound_message(&once) != once {
            failures.push(format!("{n} lines: bounding twice changed the result"));
        }
    }
    let once = bound_message(&"x".repeat(40 * 1024));
    if bound_message(&once) != once {
        failures.push("40 KiB line: bounding twice changed the result".into());
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
