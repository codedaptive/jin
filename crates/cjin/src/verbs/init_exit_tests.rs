use super::init_exit::init_exit;
use cjin_runner::RunFault;

#[test]
fn init_exits_1_for_a_failed_build_and_4_for_a_tool_fault() {
    let rows = [
        ("1:cargo metadata --locked failed: error: x", 1),
        ("4:cargo: x\ntool fault: internal; slower path: y", 4),
        ("plain words", 4),
    ];
    let wrong: Vec<String> = rows.iter().filter_map(|(error, expected)| {
        let exit = init_exit(&RunFault::Failed((*error).to_owned()));
        (exit != *expected).then(|| format!("{error:?}: exit {exit}, expected {expected}"))
    }).collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
