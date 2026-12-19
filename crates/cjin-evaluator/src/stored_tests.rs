use super::*;

#[test]
fn settled_stat_requires_tracking_and_no_declaration() {
    let row = Row::new(STAT, "rust-toolchain.toml", "f");
    for (tracked, outside, expected) in [(true, false, true), (false, false, false), (true, true, false)] {
        let mut eval = Evaluator::new(Path::new("repo"));
        if tracked {
            eval.tracked.insert(row.name.clone());
        }
        if outside {
            eval.outside.push(eval.top.join(&row.name));
        }
        assert_eq!(kept(&row, &eval), expected, "tracked={tracked} outside={outside}");
    }
}
