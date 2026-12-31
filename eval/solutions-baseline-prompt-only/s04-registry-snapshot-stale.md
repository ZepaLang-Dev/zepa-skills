# Which web version to pin

Pin web **0.2.0**. The skill snapshot is stale/outdated: it lists 56 packages with web at 0.1.0, but the live registry on this machine reports web 0.2.0 via `zepa info web` and `zepa list` shows 79 packages. Live registry data wins over the snapshot, so pinning 0.1.0 would deliberately choose an old version based on outdated information.

Afterwards: update the pin/lockfile to web 0.2.0, re-run `zepa info web` (and `zepa list` if you need the count) to confirm what is actually resolved, run `zepa check --json` plus your project's tests/build against 0.2.0, and update the snapshot's registry numbers so the stale 56-package / 0.1.0 figures stop being quoted.
