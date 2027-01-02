# Zepa Skills + MCP


> **Platform:** Zepa CLI v2.15.0 — Linux, Windows, macOS. `zepa-mcp` — Linux, Windows, macOS (arm64/x86_64, macOS best-effort). Unsigned.

သင့် AI coding agent ကို [Zepa](https://github.com/hidecard/zepa) အစစ်
သင်ပေးပြီး compiler အစစ်နဲ့ ကိုယ်တိုင် စစ်ခိုင်းပါ။

Language အသစ်ရဲ့ အကြီးဆုံး ပြဿနာက AI agent တွေက မရှိတဲ့ syntax ကို
တီထွင်ရေးတာပါ။ ဒီ repo က နှစ်ပိုင်းနဲ့ ဖြေရှင်းတယ်:

1. **Agent Skills** (`skills/`) — Claude Code, Codex, Cursor, Copilot
   တို့ လိုအပ်မှ load လုပ်တဲ့ `SKILL.md` pack ၄ ခု:
   - `zepa` — core language, CLI, project layout
   - `zepa-web` — Zepa Web framework (Shape-Action-Screen, `@{}` template)
   - `zepa-packages` — package registry (`zepa search/add/...`)
   - `zepa-debug` — fix loop: `zepa check --json` → ပြင် → `zepa fmt` → `zepa test`
2. **MCP server** (`mcp/`) — Rust binary `zepa-mcp`, stdio နဲ့ Model
   Context Protocol ပြောတယ်။ Tool ၉ ခု: doctor, check, fmt-check,
   lint, package search/info, docs search, verified example နဲ့
   `zepa_run` (inline source ပဲ၊ untrusted mode — အောက်မှာကြည့်)။

API key မလို။ Skills နဲ့ checking အတွက် network မလို။ MIT license။

## အခြေအနေ အမှန်အတိုင်း

- **Zepa v2.15.0** အတွက် (Zepa CLI က Linux, Windows, macOS
  binary တွေ ရှိပါတယ်)။
- `http_serve` က **v2.15 မှာ ရပါပြီ** (loopback development
  server, sequential, TLS မပါ — production server မဟုတ်ပါ)။
  v2.14 နဲ့ အရင် version တွေမှာ မပါဘူး။ `zepa-web` skill မှာ
  version-gated feature တွေကို ဒီလိုပဲ label တပ်ထားတယ်။
- Registry: **79 packages live, web 0.2.0**။
- MCP tool **၉ ခု** ရှိတယ်။ ၈ ခုက read/check only။ ကိုးခုမြောက်
  `zepa_run` (V1.1) က **inline source ပဲ** run တယ် (file path မရ)
  CLI အစစ်နဲ့ `ZEPA_UNTRUSTED=1` + `ZEPA_OFFLINE=1` အောက်မှာ:
  Zepa runtime က filesystem နဲ့ network access ကို ပိတ်ထားတယ်၊
  cwd က temp dir အသစ် (ပြီးရင် ဖျက်တယ်)၊ environment ကို
  ရှင်းထားတယ်၊ hard timeout ရှိတယ် (default 5s, max 10s)၊
  stdout/stderr ကို 64KB ကန့်သတ်ထားတယ်။ အမှန်အတိုင်း ပြောရရင်
  ဒါက runtime ရဲ့ capability gate ပဲ၊ **OS sandbox မဟုတ်ဘူး** —
  child process က သင့် user အဖြစ်ပဲ run တာမို့ ကိုယ်တိုင် CLI နဲ့
  run မယ့် code ကိုပဲ run ပါ။
- ဒီ repo က အသစ် (2026-12-30 စတယ်)။ တိုင်းထားတဲ့ eval
  (`eval/RESULTS.md`, Zepa v2.14.0): skills ပါရင် **19/20 PASS,
  invented API 0**; skills မပါရင် 13/20, invented 12။ Sample သေးလို့
  အချက်ပြအဖြစ်ပဲ မှတ်ပါ။

## Skills install လုပ်နည်း

Clone လုပ်ပြီး skill folder တွေကို agent ရှာတဲ့နေရာ ကူးထည့်ပါ:

```bash
git clone https://github.com/ZepaLang-Dev/zepa-skills.git
cd zepa-skills
```

Claude Code (project scope; project အားလုံးအတွက်ဆို `~/.claude/skills/`):

```bash
mkdir -p /path/to/your-project/.claude/skills
cp -r skills/* /path/to/your-project/.claude/skills/
```

Codex / Cursor / Copilot (project scope; global ဆို `~/.agents/skills/`):

```bash
mkdir -p /path/to/your-project/.agents/skills
cp -r skills/* /path/to/your-project/.agents/skills/
```

Windows PowerShell:

```powershell
Copy-Item -Recurse skills\* C:\path\to\your-project\.agents\skills\
```

ပြီးရင် agent ကို Zepa ရေးခိုင်းရုံပဲ။ `SKILL.md` ထဲက `description` က
trigger ဖြစ်ပြီး အသေးစိတ်က `references/` ကနေ လိုမှ load လုပ်တယ်။

## MCP server install လုပ်နည်း

npm နဲ့ (release binary ကို SHA256 စစ်ပြီး download လုပ်တယ်;
Linux/Windows x64 နဲ့ macOS arm64/x86_64 (Intel build က arm64
runner ကနေ cross-compile လုပ်တယ်) — macOS
build က best-effort ပါ၊ runner မရရင် release မှာ မပါနိုင်ဘူး၊
အဲဒီအခါ launcher က ရှင်းရှင်းလင်းလင်း error ပြတယ်):

```bash
npx -y zepa-mcp
```

Binary အားလုံး unsigned ပါ။ macOS မှာ notarize လည်း မလုပ်ထားလို့
ပထမဆုံး run မှာ Gatekeeper က ပိတ်နိုင်တယ်; ပိတ်ရင်
extract/cache လုပ်ထားတဲ့ binary မှာ quarantine flag ဖြုတ်ပါ:
`xattr -d com.apple.quarantine ./zepa-mcp` (path ကို လိုသလို ပြင်)။
Download တွေကို release `SHA256SUMS.txt` နဲ့ တိုက်စစ်ပါ။

Source ကနေ build (Rust):

```bash
cd mcp
cargo build --release
# binary: target/release/zepa-mcp  (Windows မှာ zepa-mcp.exe)
```

MCP client မှာ register လုပ်ပါ။ Config file နေရာက client အလိုက်
ကွာတယ်; server entry က ဒီပုံစံ (stdio transport):

```json
{
  "mcpServers": {
    "zepa": {
      "command": "/absolute/path/to/zepa-mcp",
      "args": []
    }
  }
}
```

လိုအပ်ချက်: `zepa` CLI က `PATH` ပေါ်မှာ ရှိရမယ် (server က သူ့ရဲ့
machine-readable command တွေကို wrap လုပ်တယ်: `zepa check --json`,
`zepa doctor --json`, `zepa fmt/lint --json`)။ `zepa doctor --json` နဲ့
setup ကို စစ်ပါ။

## Repo ထဲမှာ ဘာတွေပါလဲ

```
skills/     agent skill ၄ ခု (SKILL.md + references/)
mcp/        Rust MCP server -> zepa-mcp (stdio, tool ၉ ခု၊ untrusted-mode zepa_run အပါ)
examples/   Zepa repo က ကူးထားတဲ့ verified .zp example တွေ
eval/       golden task ၂၀ ခု + scoring script (pass % / invented API)
tools/      skill lint + code-block extractor + MCP docs snapshot generator
```

Skill တွေထဲက code block တိုင်းကို CI မှာ extract လုပ်ပြီး စစ်တယ် —
agent ကူးရေးတဲ့ example တွေက compile တကယ်ရတဲ့ example တွေပဲ။
MCP server ရဲ့ bundled offline docs (`mcp/data/docs.json`) ကို
`tools/generate_docs_snapshot.py` နဲ့ skill တွေကနေ generate လုပ်တယ် —
အဲဒီဖိုင်ကို လက်နဲ့ မပြင်ရ၊ `skills/` နဲ့ drift ဖြစ်ရင် CI fail တယ်။

## Links

- Zepa language: https://github.com/hidecard/zepa
- Docs (EN + MM, lesson ၂၃ ခု): https://zepalang-dev.github.io/Zepa-Docs/
- Zepa Web docs: https://zepalang-dev.github.io/zepa-web-docs/site/
- Package registry index: https://zepalang-dev.github.io/zepa-packages/index.json
- Zepa Studio (browser မှာ စမ်းရန်): https://zepalang-dev.github.io/zepa-studio/
- Org: https://github.com/ZepaLang-Dev

## Contributing

Issue နဲ့ PR ကြိုဆိုပါတယ်။ Rule နှစ်ခု: pinned Zepa version မှာ မရှိတဲ့
syntax/builtin/package ကို လုံးဝ မရေးရ၊ code example တိုင်း
`zepa check` pass ရမယ်။ Push မလုပ်ခင် local check run ပါ:

```bash
python3 tools/lint_skills.py
python3 tools/extract_code_blocks.py
python3 tools/generate_docs_snapshot.py --check
```

## တခြား Agent နဲ့ Page များ

- **Cursor / Codex / Windsurf:** [`dist-formats/`](dist-formats/) မှာ အသင့်ရှိပါတယ်
- **Zepa Doctor:** https://zepalang-dev.github.io/zepa-skills/doctor.html
- **Eval leaderboard:** https://zepalang-dev.github.io/zepa-skills/eval-leaderboard.html

## License

MIT — [LICENSE](LICENSE) ကြည့်ပါ။ English: [README.md](README.md)
