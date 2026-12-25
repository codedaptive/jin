// codechi:test zit
#[path = "support/commit_all.rs"]
mod commit_all;
#[path = "support/init_command.rs"]
mod init_command;
#[path = "support/scratch_ting.rs"]
mod scratch_ting;
#[path = "support/write.rs"]
mod write;

use commit_all::commit_all;
use init_command::init_command;
use scratch_ting::ScratchTing;
use write::write;

#[test]
fn init_lists_every_fault_with_first_fault_last_and_its_reason() {
    let mut failed = Vec::new();
    for (case, roots, first, second) in [
        (
            "first fault last",
            "\"tests/a\", \"tests/b\"",
            "the pytest runner's listing failed: py:tests/a: ",
            Some("the pytest runner's listing failed: py:tests/b: "),
        ),
        (
            "fault reason",
            "\"tests/a\"",
            "the pytest runner's listing failed: py:tests/a: cjin-intentionally-missing-python: cjin-intentionally-missing-python --collect-only tests/a: not installed\ncjin: tool fault: tool-missing; slower path: cjin-intentionally-missing-python installed, then the same command",
            None,
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let dir = tempfile::tempdir().unwrap();
            let top = dir.path();
            let ting = ScratchTing::new();
            write(top, "src/shop.py", "def value():\n    return 1\n");
            write(top, "tests/a/test_a.py", "def test_a():\n    assert True\n");
            write(top, "tests/b/test_b.py", "def test_b():\n    assert True\n");
            write(top, ".gitignore", ".ccting/\n");
            write(top, "jin.toml", &format!(
                "levels = [\"zut\", \"zit\", \"rit\"]\n\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = \"cjin-intentionally-missing-python\"\nroots = [{roots}]\n\n[[zone]]\nname = \"shop\"\npaths = [\"src\"]\n"
            ));
            commit_all(top);
            let indexed = ting.ting().arg("init").arg(top).output().unwrap();
            assert!(indexed.status.success(), "{case}: {indexed:?}");
            let out = init_command(top, &ting).output().unwrap();
            let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
            assert_eq!(out.status.code(), Some(4), "{case}: {text}");
            let first_at = text.find(first).unwrap_or_else(|| panic!("{case}: missing {first:?}: {text}"));
            if let Some(second) = second {
                let second_at = text.find(second).unwrap_or_else(|| panic!("{case}: missing {second:?}: {text}"));
                assert!(second_at < first_at, "{case}: {text}");
            }
            let stderr = String::from_utf8_lossy(&out.stderr);
            assert!(
                stderr.lines().rev().find(|line| !line.trim().is_empty())
                    .is_some_and(|line| line.starts_with("cjin: tool fault: tool-missing;")),
                "{case}: {text}"
            );
            assert!(!text.contains("never guesses them from file names"), "{case}: {text}");
        });
        if result.is_err() {
            failed.push(case);
        }
    }
    assert!(failed.is_empty(), "failed cases: {failed:?}");
}
