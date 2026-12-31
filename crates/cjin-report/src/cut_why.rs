use crate::cut_list;

pub fn cut_why(why: &[String]) -> Vec<String> {
    let (shown, more) = cut_list(why, 10);
    shown.into_iter().map(str::to_owned).chain(more).collect()
}
