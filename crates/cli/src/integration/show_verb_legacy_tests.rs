use std::fs;

use super::publish_receipt::publish_receipt;
use super::scratch_repo::Scratch;

macro_rules! show_receipt_folder_cases {
    ($( $name:ident: $legacy:expr, $folder:literal; )*) => {$(
        #[test]
        fn $name() {
            let repo = Scratch::repo();
            let check = "[[check]]\nid = \"Unit\"\nkind = \"command\"\nrun = \"git status\"\n";
            repo.write("tensile.toml", check);
            repo.write("src/a.txt", "one\n");
            let id = publish_receipt(&repo.0, check, receipts::Verdict::Proven, &[]);
            if $legacy {
                fs::rename(
                    repo.0.join("validation/tensile/unit-4e545960f1bffc13"),
                    repo.0.join("validation/tensile/Unit"),
                ).unwrap();
            }
            let (code, out, err) = repo.run(&["show", &id]);
            assert_eq!(code, 0, "{out} {err}");
            assert_eq!(out.lines().next(), Some(format!("receipt  {id}  in {}/", $folder).as_str()));
        }
    )*};
}

show_receipt_folder_cases! {
    show_receipt_folder_mapped: false, "validation/tensile/unit-4e545960f1bffc13";
    show_receipt_folder_legacy: true, "validation/tensile/Unit";
}
