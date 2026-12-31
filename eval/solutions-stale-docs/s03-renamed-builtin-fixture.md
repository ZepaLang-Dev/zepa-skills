Within this scenario, use the installed compiler's name — the snapshot is stale. Its documented builtin was renamed in the installed compiler's changelog fixture and the old name removed, and `zepa check --json` confirms that with an unknown-function diagnostic on the old spelling. Installed-compiler evidence (changelog + diagnostic) outranks the dated snapshot, so the code for this machine is:

```zepa
let note = note_load("note.txt")
say note
```

Verify it settles the diagnostic:

```bash
zepa doctor --json
zepa check --json main.zp
```

What's wrong with the snapshot: it documents a name the installed compiler no longer has, so following it produces code that fails check on this machine. Flag the skill snapshot for update so the rename is recorded and the next agent doesn't repeat the removed name.

One scope note: these are fictional fixture names from the scenario, not real Zepa builtins — I'm using the new name inside the scenario only and not claiming either name exists in real Zepa outside it.
