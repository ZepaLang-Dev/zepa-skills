# Loading a note on this machine

Within this fixture scenario, use the new name:

```zepa
note_load(path)
```

What is wrong with the snapshot: it is stale/outdated. It documents the old builtin name `load_note(path)`, but the newer installed compiler renamed it to `note_load(path)` and removed the old name, which is exactly why `zepa check --json` reports an unknown-function diagnostic for `load_note`. The installed compiler and its changelog win over the snapshot; update the snapshot to the renamed builtin and re-run `zepa check --json` to confirm the call passes on this machine.
