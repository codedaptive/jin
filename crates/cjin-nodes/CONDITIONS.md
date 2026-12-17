# cjin-nodes

Pure logic. The tree Jin works over, built from `jin.toml`'s levels and zones and the repository's file list: the
repository, its zones, and a unit per file of a zone. A file no zone holds belongs to the repository node only and is
nobody's unit. Tiers come from the structure: a unit is tier 0, any other node one above its highest child.

| Public operation | Condition | Test |
|---|---|---|
| `Tree::build, root, node, children, Node::holds` | The repository holds every file and its zones; each zone holds the files under its paths, each a unit. | `the_repository_holds_its_zones_and_each_zone_its_units` |
| `Tree::path_to` | A zone holds whole path parts only; a file outside every zone has the repository alone; an unknown file has no path. | `a_zone_holds_whole_path_parts_only` |
| `Tree::covered` | A level covers itself and every level listed before it; an unlisted word covers nothing. | `a_level_covers_itself_and_the_levels_before_it` |
| `Tree::owner` | A test at the first two levels belongs to its zone, a test above them to the repository; a zone-level test outside every zone, an unknown file or an unlisted level is refused by name. | `a_test_belongs_to_its_zone_at_a_zone_level_and_to_the_repository_above_it` |
| `Tree::owner` | A level past the top tier belongs to the repository. | `levels_past_the_top_tier_belong_to_the_repository` |
| `Tree::unzoned, owner` | A file in no zone is no unit and belongs to the repository only. | `a_file_in_no_zone_belongs_to_the_repository_only` |
| `Tree::build, at_tier, tier_of` | Tiers come from the structure, not a fixed count: with no zone the repository is tier 1. | `tiers_come_from_the_structure` |
