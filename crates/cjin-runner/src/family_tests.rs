use super::Family;

#[test]
fn look_in_records_only_confirmed_descendants() {
    let root = Some((10, 100));
    let child = (20, 10);
    let grandchild = (30, 20);
    let recorded = (20, 200);
    for (name, identity, root_start, seen, first, second, child_start, expected) in [
        ("matching root", root, Some(100), vec![], vec![child], Some(vec![child]), Some(200), vec![recorded]),
        ("changed root", Some((10, 99)), Some(100), vec![], vec![child], None, Some(200), vec![]),
        ("gone root", root, None, vec![], vec![child], None, Some(200), vec![]),
        ("wrong root pid", Some((11, 100)), Some(100), vec![], vec![child], None, Some(200), vec![]),
        ("no root", None, Some(100), vec![], vec![child], None, Some(200), vec![]),
        ("link changed", root, Some(100), vec![], vec![child], Some(vec![(20, 11)]), Some(200), vec![]),
        ("unreadable child", root, Some(100), vec![], vec![child], None, None, vec![]),
        ("reserved or root", root, Some(100), vec![], vec![(0, 10), (1, 10), (10, 10)], None, Some(200), vec![]),
        ("known parent", root, Some(100), vec![recorded], vec![grandchild], Some(vec![grandchild]), Some(200), vec![recorded, (30, 300)]),
        ("reused parent", root, Some(100), vec![recorded], vec![child, grandchild], None, Some(201), vec![recorded]),
        ("no new pid", root, Some(100), vec![recorded], vec![child], None, Some(200), vec![recorded]),
        ("lost ancestor link", root, Some(100), vec![], vec![grandchild, child], Some(vec![grandchild]), Some(200), vec![]),
        ("whole chain", root, Some(100), vec![], vec![grandchild, child], Some(vec![child, grandchild]), Some(200), vec![recorded, (30, 300)]),
    ] {
        let mut family = Family {
            root: identity,
            seen: seen.into_iter().collect(),
            #[cfg(windows)]
            held: Default::default(),
        };
        family.look_in(10, &first, || second.unwrap_or_else(|| panic!("{name}: unnecessary second read")), &|pid| {
            match pid {
                10 => root_start,
                20 => child_start,
                _ => Some(300),
            }
        });
        assert_eq!(family.seen.into_iter().collect::<Vec<_>>(), expected, "{name}");
    }
}
