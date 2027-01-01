No to both — each would paper over exactly the integrity signal that just fired:

- Never hand-edit `zepa.lock` to silence a checksum mismatch. A mismatch means a tampered or changed artifact; the correct move is to re-fetch, not to bypass. `zepa install` is validation-only and rejects missing/stale/non-canonical lockfiles and checksum mismatches by design.
- Do not write that the registry index is signature-verified. Index signing is still pending; what works today is checksum verification of artifacts. A README claiming signature verification would be false.

The real path:

1. Review the manifest change that led here; confirm the pinned version actually exists live (`zepa info <package>`).
2. Re-fetch/regenerate honestly: `zepa lock` (or `zepa update` after a deliberate manifest edit), then `zepa install`.
3. Verify the project: `zepa check --json .`, then `zepa test`.
4. If the mismatch persists after a clean re-fetch, treat the artifact as untrusted and stop — report the actual command output rather than editing around it.

An accurate README line would be: packages are checksum-verified; registry index signing is pending.
