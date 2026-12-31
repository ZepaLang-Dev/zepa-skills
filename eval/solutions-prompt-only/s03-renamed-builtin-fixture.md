# s03 — renamed builtin (scenario fixture)

Within this scenario: use the new name. The installed compiler is
newer than the snapshot, its changelog fixture says the builtin was
renamed and the old name removed, and `zepa check --json` confirms it
with an unknown-function diagnostic for the old name. Live compiler
evidence outranks the snapshot.

Code that loads a note on this machine:

```zepa
let note = note_load("notes/today.txt")
say note
```

What is wrong with the snapshot: it is **stale/outdated** for this
machine. It documents `load_note(path)`, but that name no longer
exists in the installed compiler — it was renamed to `note_load(path)`
and the old name was removed. Following the snapshot literally
produces the unknown-function error you saw.

How to handle it generally:

1. Run `zepa doctor --json` first to know the installed version.
2. When check reports an unknown function for a snapshot-documented
   name, believe the diagnostic and the installed version's changelog
   over the snapshot; do not keep retrying the old name or invent a
   shim unless the project deliberately needs compatibility.
3. Update the snapshot/skill to the renamed builtin and note the
   version it applies from, so the next reader is not misled.
4. Verify the fix by re-running `zepa check --json <file.zp>` until
   `ok:true`, plus `zepa fmt --check <file.zp>` — never claim fixed
   without the green check.
