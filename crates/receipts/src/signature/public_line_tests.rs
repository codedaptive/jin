use super::PublicLine;

#[test]
fn display_writes_the_line_alone() {
    let line = PublicLine("RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3".into());
    assert_eq!(line.to_string(), "RWQf6LRCGA9i53mlYecO4IzT51TGPpvWucNSCh1CBM0QTaLn73Y7GFO3");
}
