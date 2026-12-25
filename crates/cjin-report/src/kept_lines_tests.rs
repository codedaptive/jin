// codechi:test zut
use crate::kept_lines::kept_lines;

#[test]
fn kept_lines_says_on_each_ending_line_whether_what_finished_is_kept() {
    for (label, text, kept, expected) in [
        ("an ending line among others", "the bound passed. cut\npy:b: b listing", true,
            "the bound passed. cut. What finished is saved.\npy:b: b listing"),
        ("a runner told line not kept is untouched", "ran fail  0.50s py:t\ntest_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.", false,
            "ran fail  0.50s py:t\ntest_three was stopped, with every process it started, because Jin was told to stop; it runs again on the next call."),
        ("each ending line gains one clause", "Jin was told to stop; 1 run ended. Run the same command again to do the work. told\nthe bound passed. cut. What finished is saved.", false,
            "Jin was told to stop; 1 run ended. Run the same command again to do the work. told. What finished is not kept.\nthe bound passed. cut. What finished is not kept."),
        ("a saved Ting told line is untouched", "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.", true,
            "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept."),
        ("a not-kept Ting told line is untouched", "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept.", false,
            "ccting status was ended because Jin was told to stop, with every process it started; nothing it printed was kept."),
        ("no ending line", "1:x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.\nTing not ready: gone", true,
            "1:x was stopped, with every process it started, because Jin was told to stop; it runs again on the next call.\nTing not ready: gone"),
    ] {
        assert_eq!(kept_lines(text, kept), expected, "{label}");
    }
}
