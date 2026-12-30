# Zepa Skills + MCP

[![CI](https://github.com/ZepaLang-Dev/zepa-skills/actions/workflows/ci.yml/badge.svg)](https://github.com/ZepaLang-Dev/zepa-skills/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/ZepaLang-Dev/zepa-skills)](https://github.com/ZepaLang-Dev/zepa-skills/releases)
[![License: MIT](https://img.shields.io/github/license/ZepaLang-Dev/zepa-skills)](LICENSE)
[![Zepa pinned](https://img.shields.io/badge/Zepa-v2.14.0%20pinned-blue)](https://github.com/hidecard/zepa/releases/tag/v2.14.0)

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

- **Zepa v2.14.0** အတွက် (Linux + Windows binary; macOS ကျန်သေး)။
- `http_serve` က master မှာ **v2.15 အတွက် — v2.14 မှာ မပါဘူး**။
  `zepa-web` skill မှာ version-gated feature တွေကို ဒီလိုပဲ label တပ်ထားတယ်။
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
- Latest release: **v0.2.0** (Linux + Windows `zepa-mcp` + skills zip;
  unsigned, macOS မပါ)။ ဒီ repo က အသစ် (2026-12-30 စတယ်)။
- Eval (golden task ၂၀ ခု, `eval/RESULTS.md`): skills ပါရင် first-try
  `zepa check` pass **19/20**, final **20/20** (task verdict: 17 pass /
  2 partial / 1 fail); skills မပါတဲ့ baseline first-try **13/20**
  (2026-12-31, clean-room မဟုတ်)။ Sample သေးတာမို့ သက်သေအဖြစ် မဟုတ်ဘဲ
  signal အဖြစ်ပဲ မှတ်ပါ။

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
tools/      skill frontmatter lint + code-block extractor (CI အတွက်)
```

Skill တွေထဲက code block တိုင်းကို CI မှာ extract လုပ်ပြီး စစ်တယ် —
agent ကူးရေးတဲ့ example တွေက compile တကယ်ရတဲ့ example တွေပဲ။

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
```

Full guide: [CONTRIBUTING.md](CONTRIBUTING.md) — skill ထည့်/ပြင်နည်း,
verification rule, eval contribution နဲ့ PR flow။

## Community

- **Contribute:** [CONTRIBUTING.md](CONTRIBUTING.md) ·
  [Code of Conduct](CODE_OF_CONDUCT.md)
- **Bug report / skill တောင်းရန်:**
  [Issues](https://github.com/ZepaLang-Dev/zepa-skills/issues/new/choose)
  (template တွေက Zepa version နဲ့ `zepa check --json` output တောင်းတယ်)
- **မေးခွန်း & idea များ:**
  [Discussions](https://github.com/ZepaLang-Dev/zepa-skills/discussions)
- **Language ကိုယ်တိုင်:** [Zepa repo](https://github.com/hidecard/zepa) ·
  [Docs](https://zepalang-dev.github.io/Zepa-Docs/)

## License

MIT — [LICENSE](LICENSE) ကြည့်ပါ။ English: [README.md](README.md)
