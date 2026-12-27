pub fn changed_while(file: &str, id: &str) -> String {
    format!("{file} changed while {id} ran. Prove again when nothing is editing the tree.")
}
