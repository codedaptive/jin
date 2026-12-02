/// A JSON value, enough to read one receipt or one `--json` answer. An object keeps its members in file order.
/// `Json::parse` is in json_parse.rs.
#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Json>),
    Obj(Vec<(String, Json)>),
}

impl Json {
    /// The value of an object's member `key`; None for a missing key or a value that is not an object.
    pub fn get(&self, key: &str) -> Option<&Json> {
        match self {
            Json::Obj(members) => members.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Json::Num(n) => Some(*n),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Json::Str(s) => Some(s),
            _ => None,
        }
    }

    /// Every string value in this value and everything inside it, in file order (member names are not values).
    /// For a check that a word appears somewhere in a part whose exact shape the spec leaves open.
    pub fn strings(&self) -> Vec<&str> {
        let mut leaves = Vec::new();
        self.leaves(&mut leaves);
        leaves.into_iter().filter_map(Json::as_str).collect()
    }

    /// Every number in this value and everything inside it, in file order.
    pub fn numbers(&self) -> Vec<f64> {
        let mut leaves = Vec::new();
        self.leaves(&mut leaves);
        leaves.into_iter().filter_map(Json::as_f64).collect()
    }

    fn leaves<'a>(&'a self, out: &mut Vec<&'a Json>) {
        match self {
            Json::Arr(items) => items.iter().for_each(|item| item.leaves(out)),
            Json::Obj(members) => members.iter().for_each(|(_, value)| value.leaves(out)),
            leaf => out.push(leaf),
        }
    }
}
