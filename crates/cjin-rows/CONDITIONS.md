# cjin-rows

Data. A row identifies an input in one recorded state.

| Public operation | Condition | Test |
|---|---|---|
| `Row::new` | Kind, name and hash all participate in identity. | `identity_includes_kind_name_and_hash` |
