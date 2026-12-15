# cjin-receipt

| Public operation | Condition | Test |
|---|---|---|
| `Receipt::new` | A receipt is only ever a pass: a held test or child that is not a pass is refused by name. Files, outside hashes and child ids survive; a new receipt stands for only the tests it holds. | `a_receipt_is_only_ever_a_pass` |
| `Receipt::id` | SHA-256 covers the fields, the file and outside hashes and what it stands for (complete or partial) included, independently of test and child ordering. | `receipt_id_is_canonical` |
| `Receipt::changed` | Names the files edited, new or gone since the receipt. | `a_receipt_names_the_files_changed_since_it` |
