// codechi:test zut
use crate::Refused;
use cjin_runner::StopKind;

#[test]
fn record_stop_keeps_root_diagnosis_and_bounded_stop() {
    let diagnosis = (1..=60).map(|n| format!("l{n}")).collect::<Vec<_>>().join("\n");
    let tail = "11 earlier lines (35 bytes) not shown\n\
        l12\nl13\nl14\nl15\nl16\nl17\nl18\nl19\nl20\n\
        l21\nl22\nl23\nl24\nl25\nl26\nl27\nl28\nl29\nl30\n\
        l31\nl32\nl33\nl34\nl35\nl36\nl37\nl38\nl39\nl40\n\
        l41\nl42\nl43\nl44\nl45\nl46\nl47\nl48\nl49\nl50\n\
        l51\nl52\nl53\nl54\nl55\nl56\nl57\nl58\nl59\nl60";
    let told = cjin_runner::told_to_stop("x");
    let combined = format!("{diagnosis}\n{told}");
    let shown = format!("{tail}\n{told}");
    let mut refused = Refused::default();
    refused.record_stop("py:a".into(), combined.clone(), StopKind::Ended, None);
    assert_eq!(refused.stopped, Some(("py:a".into(), shown.clone(), StopKind::Ended)));
    assert_eq!(refused.messages, [format!("py:a: {shown}")]);
    assert_eq!(refused.whole, [format!("py:a: {combined}")]);
    assert_eq!(refused.failed, ["py:a"]);
}
