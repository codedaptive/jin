/// A check's `ignore` patterns and `also` paths; an `also` path is covered even where an `ignore` matches it.
#[derive(Default, Clone, Debug)]
pub struct CoverRules {
    pub ignore: Vec<String>,
    pub also: Vec<String>,
}
