// codechi:test zit
#![cfg(unix)]

use crate::commit_all::commit_all;
use crate::init_command::init_command;
use crate::interpreter::interpreter;
use crate::ready_ting::ready_ting;
use crate::scratch_ting::ScratchTing;
use crate::write::write;

#[test]
fn init_names_a_root_whose_listing_changed_during_collection() {
    let repo = tempfile::tempdir().unwrap();
    let top = repo.path();
    write(top, "jin.toml", &format!(
        "levels = [\"zut\", \"zit\", \"rit\"]\n[[runner]]\nname = \"py\"\nkind = \"pytest\"\nprogram = {}\nroots = [\"z\"]\n[[zone]]\nname = \"z\"\npaths = [\"z\"]\n",
        serde_json::to_string(&interpreter()).unwrap()
    ));
    write(top, ".gitignore", ".ccting/\n__pycache__/\n.pytest_cache/\n");
    write(top, "z/test_a.py", "with open(__file__, 'a') as f:\n    f.write('\\n')\n");
    commit_all(top);
    let ting = ScratchTing::new();
    ready_ting(&ting);
    let out = init_command(top, &ting).output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let text = format!("{stdout}\n{stderr}");
    assert!(text.contains("finding: py:z: z/test_a.py changed while z's listing was built; z is not listed, and how many tests are left is not yet known."),
        "exit={:?}\nstdout={stdout}\nstderr={stderr}", out.status.code());
}
