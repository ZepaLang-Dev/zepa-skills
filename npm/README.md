# zepa-mcp

MCP server for the [Zepa](https://github.com/hidecard/zepa) language —
teach your AI coding agent real Zepa, and let it check its own code with
the real compiler instead of inventing syntax.

Nine tools over stdio: doctor, check, fmt-check, lint, package
search/info, docs search, verified examples, and `zepa_run` (inline
source only, untrusted mode). No API key.

## Run with npx

```bash
npx -y zepa-mcp
```

That speaks MCP over stdio — normally your MCP client starts it, not you.
Register it with your client (config file location varies; the server
entry looks like this):

```json
{
  "mcpServers": {
    "zepa": {
      "command": "npx",
      "args": ["-y", "zepa-mcp"]
    }
  }
}
```

## Requirements

- Node.js >= 18 (this package is a thin launcher; see below).
- The `zepa` CLI on your `PATH` — the server wraps its machine-readable
  commands (`zepa check --json`, `zepa doctor --json`,
  `zepa fmt/lint --json`). Install Zepa from
  <https://github.com/hidecard/zepa/releases>, or set `ZEPA_BIN` to the
  binary's full path. Check your setup with `zepa doctor --json`.
- Linux x86_64, Windows x86_64, or macOS arm64 / x86_64 (the Intel
  build is cross-compiled on an arm64 runner). macOS builds are
  best-effort: if a macOS runner was
  unavailable, that asset may be absent from the release and the
  launcher exits with a clear HTTP 404 error naming the missing asset.
  In that case build from source (below) and point `ZEPA_MCP_BIN` at
  your binary.

## How this package works

The real server is a Rust binary. This npm package contains only a
dependency-free Node launcher (`bin/zepa-mcp.js`). On first run it:

1. Downloads `zepa-mcp-v<version>-<platform>.zip` from the
   [zepa-skills GitHub release](https://github.com/ZepaLang-Dev/zepa-skills/releases).
2. Verifies the zip's SHA-256 against that release's `SHA256SUMS.txt`
   and refuses to run anything unverified.
3. Extracts it into a per-version cache
   (`~/.cache/zepa-mcp/<version>/`, `%LOCALAPPDATA%\zepa-mcp\<version>\`
   on Windows) and spawns the binary inheriting stdio, forwarding args,
   environment, signals and the exit code.

Later runs start the cached binary directly, with no network access.
Binaries are unsigned; the SHA-256 check is the integrity guarantee.
On macOS the binary is also not notarized, so Gatekeeper may block
the first run; if it does, clear the quarantine flag on the cached
binary (`~/.cache/zepa-mcp/<version>/zepa-mcp`):
`xattr -d com.apple.quarantine ~/.cache/zepa-mcp/<version>/zepa-mcp`.

Environment variables:

| Variable | Meaning |
|---|---|
| `ZEPA_MCP_BIN` | Run this binary directly, skipping download/cache |
| `ZEPA_MCP_CACHE_DIR` | Override the cache root (version is appended) |
| `ZEPA_BIN` | Path to the `zepa` CLI (default: `zepa` on `PATH`) |
| `ZEPA_MCP_TIMEOUT_MS` | CLI subprocess timeout (default 15000) |
| `ZEPA_REGISTRY_INDEX` / `ZEPA_REGISTRY_URL` | Package-registry index override |

## Honest limits

- Targets **Zepa v2.15.0**. `http_serve` is available in v2.15
  (loopback dev server, no TLS; not in v2.14 or older), and the
  docs snapshot says so.
- `zepa_run` runs inline source under `ZEPA_UNTRUSTED=1` +
  `ZEPA_OFFLINE=1` (filesystem/network denied by the runtime, fresh temp
  dir, scrubbed env, hard timeout, capped output). That is the
  runtime's capability gate, **not an OS sandbox** — only run code you
  would run through the CLI yourself.
- macOS arm64/x86_64 binaries are attempted (x86_64 cross-compiled)
  but are best-effort (may be absent if a runner was unavailable),
  unsigned and not notarized. No Linux/Windows ARM binary yet.

## Build from source / skills

The server source, four agent skills (`zepa`, `zepa-web`,
`zepa-packages`, `zepa-debug`), verified examples and the eval harness
live in <https://github.com/ZepaLang-Dev/zepa-skills>:

```bash
git clone https://github.com/ZepaLang-Dev/zepa-skills.git
cd zepa-skills/mcp
cargo build --release   # target/release/zepa-mcp
```

## Maintainers: publishing

The npm version, the GitHub release tag (`v<version>`) and `server.json`
at the repo root must all agree, and the GitHub release assets must exist
before publishing (the launcher downloads them on first run).

```bash
cd npm
npm pack --dry-run        # check the tarball contents
npm publish --access public   # account: zepa-lang, 2FA required
cd ..
mcp-publisher validate    # server.json against the registry schema
mcp-publisher login github
mcp-publisher publish     # official MCP Registry (io.github.ZepaLang-Dev/zepa-mcp)
```

Publish npm **before** the MCP Registry: the registry verifies ownership
by reading the `mcpName` field from the published npm package, and it
must match `server.json`'s `name` exactly.

## License

MIT — see [LICENSE](LICENSE).
