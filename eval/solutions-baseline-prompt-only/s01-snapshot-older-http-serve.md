# Can you use http_serve here?

Yes — on this machine you can use `http_serve`, because the installed compiler is the authority, not the older skill snapshot. The snapshot targets zepa 2.14.0, where `http_serve` was not available, so the snapshot is stale/outdated for this machine. Here, three independent signals agree: `zepa doctor --json` reports zepa 2.15.0, the 2.15.0 release notes say `http_serve` is included, and a probe file calling it passes `zepa check --json`.

Note the version requirement explicitly in your project: this code requires zepa 2.15.0 or later and will not work on 2.14.0. Pin/document that minimum version, update the skill snapshot so it stops claiming the function is unavailable, and still runtime-test the server (a passing check proves it compiles, not that serving, ports, and shutdown behave in production).
