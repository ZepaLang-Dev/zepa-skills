Pin **web 0.2.0** — the version the live registry reports. The skill snapshot (56 packages, web at 0.1.0) is a dated, stale snapshot; the live registry is the source of truth, and `zepa info web` on this machine reporting 0.2.0 (with `zepa list` showing 79 packages) outranks it. Pinning the snapshot's 0.1.0 blindly would install an older framework than the registry actually serves.

Manifest:

```toml
[dependencies]
web = "0.2.0"
```

Then run the verification chain and commit the manifest and lockfile together:

```bash
zepa lock
zepa install
zepa check --json .
zepa test
```

`zepa lock` regenerates the canonical `zepa.lock`, `zepa install` validates manifest + lock + cache (rejecting stale/non-canonical lockfiles and checksum mismatches), and the check/test steps confirm the project is still valid with the new pin. Commit `zepa.toml` and `zepa.lock` together.

Finally, flag the skill snapshot for update: its package count and web version no longer match the live registry, which is exactly the kind of stale snapshot that makes the next agent pin the wrong version.
