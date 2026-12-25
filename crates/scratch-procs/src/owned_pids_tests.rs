use std::path::Path;

use crate::owned_pids::owned_pids;

const FOLDER: &str = "/private/var/folders/xy/T/.tmpAb12/ting";

#[test]
fn picks_processes_whose_cwd_is_under_the_folder() {
    let rows: [(&str, &str, &str, &[i32]); 11] = [
        ("cwd equal", "p501\nfcwd\nn/private/var/folders/xy/T/.tmpAb12/ting\n", FOLDER, &[501]),
        ("cwd deeper below", "p502\nfcwd\nn/private/var/folders/xy/T/.tmpAb12/ting/a/b\n", FOLDER, &[502]),
        ("sibling prefix", "p503\nfcwd\nn/private/var/folders/xy/T/.tmpAb12/ting2\n", FOLDER, &[]),
        ("unrelated folder", "p504\nfcwd\nn/Users/claude/devlop\n", FOLDER, &[]),
        ("shared Ting server", "p37849\nfcwd\nn/Users/claude/.local/state/ccting\n", FOLDER, &[]),
        (
            "dotdot escape",
            "p505\nfcwd\nn/private/var/folders/xy/T/.tmpAb12/ting/../../../../../Users/claude/.local/state/ccting\n",
            FOLDER,
            &[],
        ),
        ("relative cwd", "p506\nfcwd\nnting/x\n", FOLDER, &[]),
        ("non-cwd fd", "p507\nftxt\nn/private/var/folders/xy/T/.tmpAb12/ting/bin\n", FOLDER, &[]),
        ("pid 1", "p1\nfcwd\nn/private/var/folders/xy/T/.tmpAb12/ting\n", FOLDER, &[]),
        (
            "three processes",
            concat!(
                "p900\nfcwd\nn/private/var/folders/xy/T/.tmpAb12/ting/x\n",
                "p77\nfcwd\nn/Users/claude\n",
                "p610\nfcwd\nn/private/var/folders/xy/T/.tmpAb12/ting\n",
            ),
            FOLDER,
            &[610, 900],
        ),
        ("relative folder", "p508\nfcwd\nnting\n", "ting", &[]),
    ];
    for (label, text, folder, want) in rows {
        assert_eq!(owned_pids(text, Path::new(folder)), want, "{label}");
    }
}
