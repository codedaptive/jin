# cjin-receipt

| Public operation | Condition | Test |
|---|---|---|
| `Receipt::new` | Every held test and child must pass. Child ids survive. | `pass_requires_every_test_and_child` |
| `Receipt::id` | SHA-256 covers the fields independently of test and child ordering. | `receipt_id_is_canonical` |
