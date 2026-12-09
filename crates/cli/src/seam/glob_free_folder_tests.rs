use super::glob_free_folder::glob_free_folder;

#[test]
fn glob_free_folder_names_the_nearest_folder_without_a_glob() {
    let rows = [
        ("fixtures/st*r/data.txt", "fixtures"),
        ("a/b/c*.txt", "a/b"),
        ("x*.txt", "."),
        ("a*/b/c.txt", "."),
        ("a/b?/c/d", "a"),
        ("a/b/c.txt", "a/b"),
    ];
    for (path, folder) in rows {
        assert_eq!(glob_free_folder(path), folder, "{path}");
    }
}
