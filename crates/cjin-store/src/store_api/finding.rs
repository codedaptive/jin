pub enum Finding<'a> {
    Feedback { kind: &'a str, tests: &'a [String], message: String },
    Event { kind: &'a str, test: &'a str, files: Vec<String>, message: String },
}
