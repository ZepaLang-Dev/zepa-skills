#!/usr/bin/env python3
"""Keep the pinned Zepa version in one place.

`config/zepa-version.json` is the single source of truth for the
released Zepa version the skills target. A handful of files must
repeat that version (CI downloads that binary, skill frontmatter
declares it, the MCP server reports it, ...). This script knows
those pin sites -- anchored patterns with an expected match count,
never a blind find/replace -- and can verify or rewrite them.

Usage:
  python3 tools/update_version.py                 # dry-run report
  python3 tools/update_version.py --check         # CI: fail on drift
  python3 tools/update_version.py --to 2.15.0     # dry-run a bump (diff)
  python3 tools/update_version.py --to 2.15.0 --apply
  python3 tools/update_version.py --apply         # sync sites to config
  python3 tools/update_version.py --root /tmp/copy --to 9.9.9 --apply

Dry-run is the default: nothing is written without --apply.
All sites are validated (pattern found exactly the expected number
of times) before anything is written, so a renamed/moved pin site
fails the whole run instead of half-applying. Each file is written
via a temp file + rename; the config is written last.

Deliberately NOT rewritten (they are history or semantics, not the
current pin -- review them by hand on a bump):
  - eval/RESULTS.md, eval/solutions-*/, eval/results-*/ and
    examples/README.md: what was measured/verified on a past version.
  - Version-gated prose in skills/README ("http_serve is not in
    vX, master for vY"): on a bump the *meaning* changes, so
    a human must re-scope these claims, not a regex.
  - .github/workflows/release.yml release notes: written per release.
  - eval/tasks-stale-docs.json: its target field describes a
    snapshot-vs-installed scenario, not the pin.
  - docs/doctor.html, docs/eval-leaderboard.html: version-choice /
    measured-results pages; update by hand.
  - Generated files: dist-formats/ (tools/export_formats.py) and
    mcp/data/docs.json (tools/generate_docs_snapshot.py) derive
    the version from the skills -- regenerate them after a bump,
    never hand-edit. mcp/data/examples.json is hand-curated:
    update its zepa_version/note by hand on a bump.
  - readme-link-patch/: a frozen patch against another repo.

Exit codes: 0 ok/in-sync, 1 drift or a pin site did not match,
2 usage error. Stdlib only.
"""

import argparse
import difflib
import json
import os
import re
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONFIG_REL = "config/zepa-version.json"
VERSION_RE = re.compile(r"^\d+\.\d+\.\d+$")

# Pin sites: (path or glob, regex with one (?P<v>...) group holding
# the version, expected matches per file). Patterns are anchored to
# the surrounding words so historical mentions of the same number in
# the same file are left alone.
SITES = [
    (".github/workflows/ci.yml",
     r'ZEPA_VERSION:\s*"(?P<v>\d+\.\d+\.\d+)"', 1),
    ("skills/*/SKILL.md",
     r'(?m)^\s+zepa-version:\s*"(?P<v>\d+\.\d+\.\d+)"', 1),
    ("skills/*/SKILL.md",
     r"(?m)^compatibility:.*?\bv(?P<v>\d+\.\d+\.\d+)", 1),
    ("mcp/src/main.rs",
     r'const ZEPA_DOCS_VERSION: &str = "(?P<v>\d+\.\d+\.\d+)";', 1),
    ("mcp/src/main.rs",
     r"Bundled docs describe Zepa v(?P<v>\d+\.\d+\.\d+);", 1),
    ("mcp/src/main.rs",
     r"offline Zepa docs \(v(?P<v>\d+\.\d+\.\d+) snapshot\)", 1),
    ("eval/tasks.json",
     r'"target_zepa_version":"(?P<v>\d+\.\d+\.\d+)"', 1),
    ("eval/tasks-adversarial.json",
     r'"target_zepa_version":"(?P<v>\d+\.\d+\.\d+)"', 1),
    # Badge text + badge link target, and the Honest-status target.
    # The measured-eval line ("Zepa v2.14.0): with skills 19/20") is
    # history and intentionally not matched.
    ("README.md", r"badge/Zepa-v(?P<v>\d+\.\d+\.\d+)%20pinned", 1),
    ("README.md", r"badge/Zepa-v[\d.]+%20pinned-blue\)\]\(https://github\.com/hidecard/zepa/releases/tag/v(?P<v>\d+\.\d+\.\d+)\)", 1),
    ("README.md", r"Targets \*\*Zepa v(?P<v>\d+\.\d+\.\d+)\*\*", 1),
    ("README_MM.md", r"(?m)^- \*\*Zepa v(?P<v>\d+\.\d+\.\d+)\*\*", 1),
    ("CONTRIBUTING.md", r"currently\s+\*\*v(?P<v>\d+\.\d+\.\d+)\*\*", 1),
    ("npm/README.md", r"Targets \*\*Zepa v(?P<v>\d+\.\d+\.\d+)\*\*", 1),
    (".github/ISSUE_TEMPLATE/bug_report.yml",
     r"skills currently pin v(?P<v>\d+\.\d+\.\d+)", 1),
    (".github/ISSUE_TEMPLATE/bug_report.yml",
     r'placeholder: "e\.g\. (?P<v>\d+\.\d+\.\d+)"', 1),
    (".github/ISSUE_TEMPLATE/skill_request.yml",
     r"\(currently v(?P<v>\d+\.\d+\.\d+)\)", 1),
    (".github/PULL_REQUEST_TEMPLATE.md",
     r"\(currently v(?P<v>\d+\.\d+\.\d+)\)", 1),
]

MANUAL_REVIEW = [
    "version-gated prose in skills/ + README.md/README_MM.md "
    "('not in vX', 'master for vY') -- re-scope by hand",
    "docs/doctor.html + docs/eval-leaderboard.html (version pages)",
    ".github/workflows/release.yml release notes for the new release",
    "regenerate: python3 tools/generate_docs_snapshot.py && "
    "python3 tools/export_formats.py",
    "re-run the docs-drift gate / eval on the new binary before "
    "claiming the bump is verified",
]


class VersionError(Exception):
    pass


def load_config(root):
    path = root / CONFIG_REL
    if not path.is_file():
        raise VersionError(f"{CONFIG_REL}: not found under {root}")
    try:
        data = json.loads(path.read_text(encoding="utf-8"))
    except ValueError as exc:
        raise VersionError(f"{CONFIG_REL}: invalid JSON: {exc}")
    version = data.get("zepa_version")
    if not isinstance(version, str) or not VERSION_RE.match(version):
        raise VersionError(
            f"{CONFIG_REL}: zepa_version must be X.Y.Z, got {version!r}")
    return data, version


def collect_sites(root):
    """[(rel_path, pattern, expected)] with globs expanded, sorted."""
    sites = []
    for rel, pattern, expected in SITES:
        if "*" in rel:
            matches = sorted(root.glob(rel))
            if not matches:
                raise VersionError(f"{rel}: glob matched no files")
            for path in matches:
                sites.append((path.relative_to(root).as_posix(),
                              pattern, expected))
        else:
            sites.append((rel, pattern, expected))
    return sites


def plan(root, target):
    """Validate every site; return {rel: (old_text, new_text)}.

    Raises VersionError listing every problem found, before any
    write happens.
    """
    problems = []
    changes = {}
    seen = {}
    for rel, pattern, expected in collect_sites(root):
        path = root / rel
        if rel not in seen:
            if not path.is_file():
                problems.append(f"{rel}: file not found")
                seen[rel] = None
                continue
            seen[rel] = path.read_text(encoding="utf-8")
        text = seen[rel]
        if text is None:
            continue
        found = list(re.finditer(pattern, text))
        if len(found) != expected:
            problems.append(
                f"{rel}: pattern {pattern!r} matched {len(found)} "
                f"time(s), expected {expected} -- pin site moved? "
                "Update SITES in tools/update_version.py.")
            continue
        # Splice only the version group, preserving everything else.
        new_text = text
        for m in reversed(found):
            start, end = m.span("v")
            new_text = new_text[:start] + target + new_text[end:]
        seen[rel] = new_text
        if new_text != text or rel in changes:
            original = changes.get(rel, (text, text))[0]
            changes[rel] = (original, new_text)
    if problems:
        raise VersionError("\n".join(problems))
    # Drop no-op entries (already at target).
    return {rel: pair for rel, pair in changes.items()
            if pair[0] != pair[1]}


def current_values(root):
    """{rel: [versions found]} for --check reporting."""
    values = {}
    problems = []
    for rel, pattern, expected in collect_sites(root):
        path = root / rel
        if not path.is_file():
            problems.append(f"{rel}: file not found")
            continue
        found = [m.group("v") for m in
                 re.finditer(pattern, path.read_text(encoding="utf-8"))]
        if len(found) != expected:
            problems.append(
                f"{rel}: pattern {pattern!r} matched {len(found)} "
                f"time(s), expected {expected}")
        values.setdefault(rel, []).extend(found)
    return values, problems


def write_atomic(path, text):
    fd, tmp = tempfile.mkstemp(dir=str(path.parent),
                               prefix=path.name + ".", suffix=".tmp")
    try:
        with os.fdopen(fd, "w", encoding="utf-8", newline="") as fh:
            fh.write(text)
        os.replace(tmp, path)
    except BaseException:
        try:
            os.unlink(tmp)
        except OSError:
            pass
        raise


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--to", metavar="X.Y.Z",
                    help="new pinned version (default: config value)")
    ap.add_argument("--apply", action="store_true",
                    help="write changes (default is dry-run)")
    ap.add_argument("--check", action="store_true",
                    help="verify every pin site matches the config; "
                         "exit 1 on drift (implies no writing)")
    ap.add_argument("--root", default=str(ROOT),
                    help="repo root (default: this repo; point at a "
                         "copy to test a bump safely)")
    args = ap.parse_args(argv)
    if args.check and (args.apply or args.to):
        ap.print_usage(sys.stderr)
        print("error: --check cannot combine with --apply/--to",
              file=sys.stderr)
        return 2
    if args.to and not VERSION_RE.match(args.to):
        print(f"error: --to must be X.Y.Z, got {args.to!r}",
              file=sys.stderr)
        return 2

    root = Path(args.root).resolve()
    try:
        config, pinned = load_config(root)
        if args.check:
            values, problems = current_values(root)
            drift = [f"{rel}: {sorted(set(vs))} != config {pinned}"
                     for rel, vs in sorted(values.items())
                     if set(vs) != {pinned}]
            for line in problems + drift:
                print(f"drift: {line}")
            if problems or drift:
                print(f"version check FAILED: config pins {pinned}; "
                      "run tools/update_version.py --apply to sync")
                return 1
            total = sum(len(vs) for vs in values.values())
            print(f"version check ok: {total} pin site(s) in "
                  f"{len(values)} file(s) all at {pinned} "
                  f"({CONFIG_REL})")
            return 0

        target = args.to or pinned
        changes = plan(root, target)
    except VersionError as exc:
        print(f"error: {exc}", file=sys.stderr)
        return 1

    if target == pinned and not changes:
        print(f"already in sync: every pin site is at {pinned} "
              f"({CONFIG_REL})")
        return 0

    verb = "applying" if args.apply else "dry-run (no files written)"
    print(f"{verb}: pinned Zepa {pinned} -> {target}, "
          f"{len(changes)} file(s) to change")
    for rel in sorted(changes):
        old, new = changes[rel]
        diff = difflib.unified_diff(
            old.splitlines(keepends=True), new.splitlines(keepends=True),
            fromfile=rel, tofile=rel + " (new)")
        sys.stdout.writelines(
            line if line.endswith("\n") else line + "\n" for line in diff)

    if not args.apply:
        print("re-run with --apply to write these changes")
        return 0

    for rel in sorted(changes):
        write_atomic(root / rel, changes[rel][1])
        print(f"wrote {rel}")
    if target != pinned:
        config["zepa_version"] = target
        write_atomic(root / CONFIG_REL,
                     json.dumps(config, indent=2, ensure_ascii=False) + "\n")
        print(f"wrote {CONFIG_REL}")
    print("manual review still needed (not rewritten by design):")
    for item in MANUAL_REVIEW:
        print(f"  - {item}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
