#!/usr/bin/env python3
"""Generate the MCP docs snapshot (mcp/data/docs.json) from skills/.

The skills are the source of truth for what agents are taught about
Zepa, so the offline docs bundled into the MCP server are generated
from designated skill sections instead of being hand-copied into
JSON, where they silently drift. Each snapshot entry keeps a stable
id/title (the `zepa://docs/<id>` resource URIs and the topics named
by `zepa_docs_search` do not change); only the body is extracted,
verbatim, from the section(s) listed in TOPICS below.

To change what the MCP server teaches, edit the skill section, then
regenerate and commit both files:

  python3 tools/generate_docs_snapshot.py           # rewrite snapshot
  python3 tools/generate_docs_snapshot.py --check   # CI: fail on drift

The output is deterministic (no timestamp): regenerating an
unchanged tree is a no-op, so --check is a pure drift test.
`zepa_version` is read from the skills' frontmatter
(metadata.zepa-version, which must agree across all skills) and
cross-checked against ZEPA_DOCS_VERSION in mcp/src/main.rs and
config/zepa-version.json (the single source of truth; see
tools/update_version.py), so a version bump that forgets any side
fails here instead of shipping a snapshot that claims the wrong
release.

Exit codes: 0 ok / no drift, 1 drift or generation error,
2 usage error. Stdlib only.
"""

import difflib
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DEFAULT_OUT = ROOT / "mcp" / "data" / "docs.json"

# Stable snapshot topics: (id, title, [(skill file, section heading)]).
# A body is the markdown under the named heading, up to the next
# heading of the same or higher level (an H1 maps to its intro only,
# stopping at the first H2). Headings inside fenced code
# blocks are ignored, so `# comment` lines in examples never split
# a section. Renaming a heading fails generation loudly; update the
# heading here in the same commit.
TOPICS = [
    (
        "cli",
        "CLI essentials",
        [("skills/zepa/references/stdlib-and-cli.md", "CLI reference")],
    ),
    (
        "check-json",
        "zepa check --json diagnostic schema",
        [
            ("skills/zepa-debug/references/diagnostics.md", "JSON envelopes"),
            ("skills/zepa-debug/references/diagnostics.md", "zepa check --json"),
        ],
    ),
    (
        "doctor-fmt-lint",
        "zepa doctor, fmt, lint (AI-agent tools)",
        [
            (
                "skills/zepa-debug/references/diagnostics.md",
                "zepa doctor / fmt / lint --json",
            )
        ],
    ),
    (
        "language-basics",
        "Language at a glance",
        [
            ("skills/zepa/SKILL.md", "Language essentials"),
            ("skills/zepa/SKILL.md", "Builtins you may use"),
            ("skills/zepa/SKILL.md", "Honest limits (state them when relevant)"),
        ],
    ),
    (
        "packages",
        "Packages and registry",
        [
            ("skills/zepa-packages/SKILL.md", "Zepa packages & registry"),
            ("skills/zepa-packages/SKILL.md", "Choosing a package"),
            (
                "skills/zepa-packages/SKILL.md",
                "Lockfile & registry internals (when debugging)",
            ),
        ],
    ),
    (
        "web-limits",
        "Zepa Web honest limits (v2.14)",
        [("skills/zepa-web/SKILL.md", "Honest limits (current, verified)")],
    ),
]

HEADING_RE = re.compile(r"^(#{1,6})\s+(.*?)\s*$")
FENCE_RE = re.compile(r"^\s*(`{3,}|~{3,})")
SKILL_VERSION_RE = re.compile(r'^\s+zepa-version:\s*"?([^"\s]+)"?\s*$', re.M)
RUST_VERSION_RE = re.compile(r'const ZEPA_DOCS_VERSION: &str = "([^"]+)";')


class GenerateError(Exception):
    pass


def extract_section(rel_path, heading):
    """Return the markdown body under `heading` in ROOT/rel_path."""
    path = ROOT / rel_path
    if not path.is_file():
        raise GenerateError(f"{rel_path}: source file not found")
    lines = path.read_text(encoding="utf-8").splitlines()
    # Index headings outside fenced code blocks: (line_no, level, text).
    headings = []
    fence = None
    for i, line in enumerate(lines):
        m = FENCE_RE.match(line)
        if m:
            marker = m.group(1)[0]
            if fence is None:
                fence = marker
            elif fence == marker:
                fence = None
            continue
        if fence is not None:
            continue
        m = HEADING_RE.match(line)
        if m:
            headings.append((i, len(m.group(1)), m.group(2)))
    matches = [h for h in headings if h[2] == heading]
    if not matches:
        raise GenerateError(
            f"{rel_path}: heading {heading!r} not found "
            "(renamed? update TOPICS in tools/generate_docs_snapshot.py)"
        )
    if len(matches) > 1:
        raise GenerateError(
            f"{rel_path}: heading {heading!r} appears {len(matches)} times; "
            "snapshot sections must be unambiguous"
        )
    start, level, _ = matches[0]
    # H1 = intro only (stop at first H2); deeper headings include
    # their subsections, stopping at the same or a higher level.
    threshold = max(level, 2)
    end = len(lines)
    for line_no, other_level, _ in headings:
        if line_no > start and other_level <= threshold:
            end = line_no
            break
    body = "\n".join(line.rstrip() for line in lines[start + 1 : end]).strip("\n")
    if not body.strip():
        raise GenerateError(f"{rel_path}: section {heading!r} is empty")
    return body


def pinned_zepa_version():
    """The one Zepa version every skill and the MCP server must agree on."""
    versions = {}
    for skill_md in sorted((ROOT / "skills").glob("*/SKILL.md")):
        m = SKILL_VERSION_RE.search(skill_md.read_text(encoding="utf-8"))
        if not m:
            raise GenerateError(
                f"{skill_md.relative_to(ROOT)}: no metadata.zepa-version "
                "in frontmatter"
            )
        versions[str(skill_md.relative_to(ROOT))] = m.group(1)
    if not versions:
        raise GenerateError("no skills/*/SKILL.md found")
    distinct = sorted(set(versions.values()))
    if len(distinct) != 1:
        raise GenerateError(
            "skills disagree on metadata.zepa-version: "
            + ", ".join(f"{p}={v}" for p, v in versions.items())
        )
    version = distinct[0]
    main_rs = ROOT / "mcp" / "src" / "main.rs"
    m = RUST_VERSION_RE.search(main_rs.read_text(encoding="utf-8"))
    if not m:
        raise GenerateError("mcp/src/main.rs: ZEPA_DOCS_VERSION not found")
    if m.group(1) != version:
        raise GenerateError(
            f"version mismatch: skills pin Zepa {version} but "
            f"ZEPA_DOCS_VERSION in mcp/src/main.rs is {m.group(1)}; "
            "bump both together, then regenerate"
        )
    config_path = ROOT / "config" / "zepa-version.json"
    if config_path.is_file():
        try:
            config_version = json.loads(
                config_path.read_text(encoding="utf-8"))["zepa_version"]
        except (ValueError, KeyError, TypeError) as exc:
            raise GenerateError(
                f"config/zepa-version.json: unreadable ({exc}); "
                "see tools/update_version.py")
        if config_version != version:
            raise GenerateError(
                f"version mismatch: skills pin Zepa {version} but "
                f"config/zepa-version.json (single source of truth) "
                f"says {config_version}; run "
                "tools/update_version.py --apply, then regenerate")
    return version


def build_snapshot():
    docs = []
    seen_ids = set()
    for doc_id, title, sources in TOPICS:
        if doc_id in seen_ids:
            raise GenerateError(f"duplicate topic id {doc_id!r} in TOPICS")
        seen_ids.add(doc_id)
        bodies = [extract_section(rel, heading) for rel, heading in sources]
        docs.append(
            {
                "id": doc_id,
                "title": title,
                "source": [f"{rel}#{heading}" for rel, heading in sources],
                "body": "\n\n".join(bodies),
            }
        )
    return {
        "zepa_version": pinned_zepa_version(),
        "note": (
            "Generated by tools/generate_docs_snapshot.py from the skill "
            "sections named in each entry's source. Do not edit by hand: "
            "edit the skill, then regenerate. CI fails on drift "
            "(--check)."
        ),
        "docs": docs,
    }


def render(snapshot):
    return json.dumps(snapshot, ensure_ascii=False, indent=2) + "\n"


def main(argv):
    check = False
    out = DEFAULT_OUT
    i = 1
    while i < len(argv):
        arg = argv[i]
        if arg == "--check":
            check = True
        elif arg == "--out":
            i += 1
            if i >= len(argv):
                print("error: --out needs a path")
                return 2
            out = Path(argv[i])
        else:
            print(f"error: unknown argument {arg}")
            print(__doc__)
            return 2
        i += 1
    try:
        text = render(build_snapshot())
    except GenerateError as e:
        print(f"error: {e}")
        return 1
    rel_out = out.relative_to(ROOT) if out.is_relative_to(ROOT) else out
    if check:
        if not out.is_file():
            print(f"error: {rel_out} is missing; run "
                  "python3 tools/generate_docs_snapshot.py")
            return 1
        # Compare line-ending-insensitively: a Windows checkout may
        # legitimately hold CRLF, which is not docs drift.
        current = out.read_bytes().decode("utf-8").replace("\r\n", "\n")
        if current == text:
            print(f"generate_docs_snapshot: ok ({rel_out} matches skills/)")
            return 0
        print(f"error: {rel_out} has drifted from skills/.")
        print("Run: python3 tools/generate_docs_snapshot.py "
              "(and commit the regenerated snapshot with the skill edit)")
        diff = difflib.unified_diff(
            current.splitlines(), text.splitlines(),
            fromfile=f"{rel_out} (committed)",
            tofile=f"{rel_out} (generated from skills/)",
            lineterm="",
        )
        for n, line in enumerate(diff):
            if n >= 80:
                print("... diff truncated ...")
                break
            # A stale snapshot may be minified onto one huge line;
            # never dump it whole into a CI log.
            print(line if len(line) <= 200 else line[:197] + "...")
        return 1
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(text, encoding="utf-8", newline="\n")
    print(f"generate_docs_snapshot: wrote {rel_out} "
          f"({len(TOPICS)} topics, {len(text)} bytes)")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
