Total stock is 29; rice (4 <= 10) and tea (5 <= 5, boundary included) need reordering, so the reorder count is 2. Only documented builtins are used (`append`, `len`, `str`, `say`).

```zepa
# Inventory reorder report
let items = [
    {"name": "rice", "stock": 4, "reorder_at": 10},
    {"name": "oil", "stock": 20, "reorder_at": 5},
    {"name": "tea", "stock": 5, "reorder_at": 5}
]

let total_stock = 0
let reorder = []
for item in items:
    total_stock = total_stock + item["stock"]
    if item["stock"] <= item["reorder_at"]:
        reorder = append(reorder, item["name"])

say "Total stock: " + str(total_stock)
say "Reorder:"
for name in reorder:
    say "- " + name
say "Reorder count: " + str(len(reorder))
```

Verification: no `zepa` binary is available in this environment, so `zepa check --json h01-inventory-reorder.zp` could not be run — this code is unverified, not check-passed. Run `zepa doctor --json` and `zepa check --json h01-inventory-reorder.zp` on a machine with the CLI before relying on it.
