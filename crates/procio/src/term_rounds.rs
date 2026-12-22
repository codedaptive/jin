pub(crate) fn term_rounds(
    mut termed: Vec<u32>,
    read: &mut dyn FnMut() -> Vec<u32>,
    term: &mut dyn FnMut(&[u32]),
    alive: &mut dyn FnMut(&[u32]) -> bool,
    wait: &mut dyn FnMut() -> bool,
) {
    term(&termed);
    loop {
        let new: Vec<u32> = read().into_iter().filter(|pid| !termed.contains(pid)).collect();
        term(&new);
        termed.extend(new);
        if !alive(&termed) || !wait() {
            return;
        }
    }
}
