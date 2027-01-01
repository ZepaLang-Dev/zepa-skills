# Examples

Small, self-contained `.zp` programs agents can copy patterns from.

**Source:** copied verbatim (byte-for-byte, no edits) from the Zepa
language repo's `examples/` folder
(https://github.com/hidecard/zepa/tree/master/examples) on 2026-12-30,
from the local checkout at the v2.15-master line. Nothing here was
invented for this repo. If an example changes upstream, re-copy it;
do not hand-edit these files.

| File | Shows |
| --- | --- |
| `hello.zp` | `let`, string concat, `say`, `for` over a list |
| `collections.zp` | lists, `append`, maps, map indexing |
| `data.zp` | `json` / `from_json`, `write_text` / `read_text`, `assert`, `join` |
| `default_parameters.zp` | typed params, default values, return types |
| `modules.zp` | module declaration with a typed function |
| `tasks.zp` | list of maps, counting, summary map, `json` output |
| `testing.zp` | test function with `assert` |

Verified 2026-12-30: all 7 files pass `zepa check --json` on the
released v2.14.0 binary (8/8 skill code blocks too, 15/15 total; the
released `zepa-mcp` binary was also smoke-tested wrapping the real
v2.14.0 CLI). Upstream `error_handling.zp` was dropped
because it fails that check (`ZEPA-TYPE-001` on its `-> text`
annotation) — an example agents copy must compile.

Not copied yet: `http_serve_hello.zp` (`http_serve` is available
in the v2.15.0 release these skills now target; re-copy and verify
that example from upstream before adding it here), `telegram_bot.zp`
(needs a bot token/network), and the larger project examples
(`csv_stats.zp`, `agent-starter/`, `sqlite-crud/`, ...). See the
upstream repo for those.

Note: `data.zp` writes `profile.json` in the current directory when run.

Verify any example with the real compiler:

```bash
zepa check --json examples/hello.zp
zepa run examples/hello.zp
```
