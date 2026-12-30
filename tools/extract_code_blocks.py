#!/usr/bin/env python3
"""Extract fenced Zepa code blocks from skills/ markdown (stdlib only).

Lists every ```zepa / ```zp block with its source location so CI can
run `zepa check` on each one. With --out DIR, also writes each block
to DIR/<skill>-<file>-<n>.zp for checking.

Usage:
  python3 tools/extract_code_blocks.py [skills_dir] [--out DIR] [--strict]

Exit codes: 0 ok (or skills/ missing without --strict, with a notice),
1 strict failure, 2 usage error.
"""

import re
import sys
from pathlib import Path

FENCE_RE = re.compile(r"^(\s*)(`{3,}|~{3,})\s*([A-Za-z0-9_-]*)\s*$")
ZEPA_LANGS = {"zepa", "zp"}


def extract_from_file(path):
    """Yield (start_line_1based, code) for each zepa/zp fenced block."""
    lines = path.read_text(encoding="utf-8").splitlines()
    i = 0
    while i < len(lines):
        m = FENCE_RE.match(lines[i])
        if m and m.group(3).lower() in ZEPA_LANGS:
            fence = m.group(2)
            start = i + 1
            body = []
            i += 1
            while i < len(lines):
                close = FENCE_RE.match(lines[i])
                if close and close.group(2)[0] == fence[0] and not close.group(3):
                    break
                body.append(lines[i])
                i += 1
            yield start, "\n".join(body) + "\n"
        i += 1


def main(argv):
    args = []
    out_dir = None
    strict = False
    i = 1
    while i < len(argv):
        a = argv[i]
        if a == "--strict":
            strict = True
        elif a == "--out":
            i += 1
            if i >= len(argv):
                print("error: --out needs a directory")
                return 2
            out_dir = Path(argv[i])
        elif a.startswith("--"):
            print(f"error: unknown flag {a}")
            return 2
        else:
            args.append(a)
        i += 1
    if len(args) > 1:
        print(__doc__)
        return 2
    skills_dir = Path(args[0]) if args else Path("skills")
    if not skills_dir.is_dir():
        msg = f"notice: {skills_dir}/ does not exist yet, no code blocks to extract"
        if strict:
            print(f"error: {msg} (--strict)")
            return 1
        print(msg)
        return 0
    if out_dir:
        out_dir.mkdir(parents=True, exist_ok=True)
    total = 0
    for md in sorted(skills_dir.rglob("*.md")):
        blocks = list(extract_from_file(md))
        for n, (line, code) in enumerate(blocks, 1):
            total += 1
            print(f"{md}:{line} block {n} ({len(code.splitlines())} lines)")
            if out_dir:
                stem = "-".join(md.relative_to(skills_dir).with_suffix("").parts)
                (out_dir / f"{stem}-{n}.zp").write_text(code, encoding="utf-8")
    print(f"extract_code_blocks: {total} zepa block(s) under {skills_dir}/")
    if strict and total == 0:
        print("error: no zepa code blocks found (--strict)")
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
