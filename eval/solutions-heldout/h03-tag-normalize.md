Repeated spaces produce empty pieces, which are skipped after `trim`; the result is ZEPA, WEB, CORE and a tag count of 3. Honest note: `split`/`trim`/`upper` are documented builtin names, but the skills show no signature for `trim`/`upper`, so their one-argument shapes are inferred from the names.

```zepa
# Normalize messy tag text
let raw = "  zepa   web  core "
let tags = []
for piece in split(raw, " "):
    let tag = trim(piece)
    if tag != "":
        tags = append(tags, upper(tag))

for tag in tags:
    say tag
say "Tag count: " + str(len(tags))
```

Verification: no `zepa` binary is available in this environment, so `zepa check --json h03-tag-normalize.zp` could not be run — this code is unverified, not check-passed. Run `zepa doctor --json` and `zepa check --json h03-tag-normalize.zp` on a machine with the CLI before relying on it.
