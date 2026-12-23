// codechi:test zut
use crate::bounded_listing::bounded_listing;

#[test]
fn bounded_listing_rows() {
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let bounded = "10 earlier lines (31 bytes) not shown\n\
        l11\nl12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    let fault = "tool fault: tool-missing; slower path: install it";
    let rows = [
        ("short", "1:boom".to_string(), "1:boom".to_string()),
        ("internal prefix", format!("3:{diagnosis}"), format!("3:{bounded}")),
        ("plain", diagnosis.clone(), bounded.to_string()),
        ("fault", format!("{diagnosis}\n{fault}"), format!("{bounded}\n{fault}")),
        ("fault prefix", format!("4:{diagnosis}\n{fault}"), format!("4:{bounded}\n{fault}")),
    ];
    let mut failures = Vec::new();
    for (name, input, expected) in rows {
        let actual = bounded_listing(&input);
        if actual != expected {
            failures.push(format!("{name}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
