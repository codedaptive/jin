use super::{receipt_files, write_file, World};

#[test]
fn lists_only_the_json_files_of_that_check_sorted() {
    let w = World::new();
    let dir = "validation/tensile/demo";
    write_file(&w.root, &format!("{dir}/bbbbbbbbbbbbbbbb.json"), "{}");
    write_file(&w.root, &format!("{dir}/aaaaaaaaaaaaaaaa.json"), "{}");
    write_file(&w.root, &format!("{dir}/tests-0123.txt"), "t\n");
    write_file(&w.root, &format!("{dir}/aaaaaaaaaaaaaaaa.json.minisig"), "sig");
    write_file(&w.root, &format!("{dir}/nested/cccccccccccccccc.json"), "{}");
    write_file(&w.root, "validation/tensile/other/dddddddddddddddd.json", "{}");

    let names: Vec<String> = receipt_files(&w.root, "demo")
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    assert_eq!(names, ["aaaaaaaaaaaaaaaa.json", "bbbbbbbbbbbbbbbb.json"]);
}

#[test]
fn a_missing_folder_gives_none() {
    let w = World::new();
    assert!(receipt_files(&w.root, "demo").is_empty());
}
