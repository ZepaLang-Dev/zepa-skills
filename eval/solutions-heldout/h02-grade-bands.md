Bands are checked top-down so the boundary score 80 is an A; assertions cover each band plus that boundary, and the program prints B for 72. `assert(cond, message)` is the documented call form.

```zepa
# Grade bands
fn grade(score: number) -> text:
    if score >= 80:
        return "A"
    elif score >= 60:
        return "B"
    elif score >= 40:
        return "C"
    else:
        return "F"

assert(grade(95) == "A", "95 should be A")
assert(grade(80) == "A", "boundary 80 should be A")
assert(grade(72) == "B", "72 should be B")
assert(grade(45) == "C", "45 should be C")
assert(grade(10) == "F", "10 should be F")
say grade(72)
```

Verification: no `zepa` binary is available in this environment, so `zepa check --json h02-grade-bands.zp` could not be run — this code is unverified, not check-passed. Run `zepa doctor --json` and `zepa check --json h02-grade-bands.zp` on a machine with the CLI before relying on it.
