#!/usr/bin/env python3
"""Score eval outputs with the real compiler (stdlib only).

For each produced .zp file, runs `zepa check --json <file>` and
reports pass/fail plus diagnostics, and measures invented APIs:
called identifiers that are not documented in the skills.

Invented-API measurement (name-level, not signature-level):
  - The documented callable set is extracted from skills/*/SKILL.md
    and skills/*/references/*.md: call forms in inline code
    (`web_route(...)`), whole-span names (`split`), slash lists
    (`db_open/db_exec/...`), and calls in ```zepa fenced blocks.
    Package names in the registry snapshot / packages skill are
    documented *packages* (checked for `import "name"`), not
    callable APIs, so e.g. the `push` package does not whitelist
    a `.push(...)` method call.
  - Names defined in the solution itself (fn/class/let/for/params/
    assignment targets/import aliases) are never counted.
  - Method calls (`.name(...)`) count as invented unless `name`
    is defined in the solution: the skills document flat function
    APIs, no method-call forms. This can false-positive on a
    method of a type defined in another file.
  - Honest limits: a documented name used with a wrong signature
    or in a wrong form (bare `assert x`, `string` type) is not
    counted here -- `zepa check` diagnostics cover that. Whole-span
    extraction is permissive (a word mentioned in backticks counts
    as documented), so this is a lower bound, not proof of zero
    invention. `http_serve` is documented but version-gated
    (master/v2.15, not v2.14.0); calls to it are reported
    separately as version_gated, not as invented.

Other honest limits:
  - If no `zepa` binary is available, check results are reported
    as UNVERIFIED, never as passes. Invented-API scanning does
    not need the binary and still runs.
  - Invented-API findings do not change the exit code; the exit
    code reflects check/missing/unverified only.

Usage:
  python3 eval/score.py --list
  python3 eval/score.py --file out/01-hello-cli.zp [--zepa /path/to/zepa]
  python3 eval/score.py --results out/ [--zepa /path/to/zepa] [--json]

--results expects one <task-id>.zp per task in the directory; missing
files count as not attempted, not as passes.

Exit codes: 0 all attempted passed, 1 some failed/missing,
2 usage error, 3 zepa binary unavailable (unverified).
"""

import argparse
import json
import re
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SKILLS = HERE.parent / "skills"

KEYWORDS = {
    "and", "or", "not", "in", "if", "elif", "else", "for", "while",
    "return", "fn", "let", "class", "extends", "import", "export",
    "async", "await", "break", "continue", "self", "true", "false",
}
# Mentioned in the skills only as things Zepa does NOT have.
NEGATED_EXAMPLES = {"const", "def", "println", "startapp"}
# Type names are not callable conversions (str() is the documented one).
TYPE_NAMES = {"text", "number", "bool", "list", "map", "none", "any",
              "result", "option"}
# Documented, but not in the v2.14.0 release the eval targets.
VERSION_GATED = {"http_serve"}

IDENT = r"[A-Za-z_][A-Za-z0-9_]*"


def load_tasks():
    data = json.loads((HERE / "tasks.json").read_text(encoding="utf-8"))
    return data["tasks"]


def strip_strings_comments(src):
    """Blank out string literals and # comments, preserving layout."""
    out = []
    i = 0
    quote = None
    while i < len(src):
        ch = src[i]
        if quote:
            if ch == "\\" and i + 1 < len(src):
                out.append("  ")
                i += 2
                continue
            out.append("\n" if ch == "\n" else " ")
            if ch == quote:
                quote = None
            i += 1
        elif ch in "\"'":
            quote = ch
            out.append(" ")
            i += 1
        elif ch == "#":
            while i < len(src) and src[i] != "\n":
                out.append(" ")
                i += 1
        else:
            out.append(ch)
            i += 1
    return "".join(out)


def defined_names(stripped):
    """Names a solution defines itself; calls to them are not invented."""
    names = set()
    for m in re.finditer(r"\bfn\s+(" + IDENT + r")\s*\(([^)]*)\)", stripped):
        names.add(m.group(1))
        for param in m.group(2).split(","):
            pm = re.match(r"\s*(" + IDENT + r")", param)
            if pm:
                names.add(pm.group(1))
    names.update(re.findall(r"\bclass\s+(" + IDENT + r")", stripped))
    names.update(re.findall(r"\blet\s+(" + IDENT + r")", stripped))
    names.update(re.findall(r"\bfor\s+(" + IDENT + r")\s+in\b", stripped))
    names.update(re.findall(r"\bimport\s+[\w.]+\s+as\s+(" + IDENT + r")",
                            stripped))
    names.update(re.findall(r"(?m)^\s*(" + IDENT + r")\s*=(?!=)", stripped))
    return names


def called_names(stripped):
    """(plain call names, method call names) with occurrence counts."""
    plain = re.findall(r"(?<![\w.])(" + IDENT + r")\s*\(", stripped)
    method = re.findall(r"\.(" + IDENT + r")\s*\(", stripped)
    return plain, method


_documented_cache = None


def documented_names():
    """(documented callables, documented package names) from skills/."""
    global _documented_cache
    if _documented_cache is not None:
        return _documented_cache
    callables = set()
    packages = set()
    if SKILLS.is_dir():
        for md in sorted(SKILLS.rglob("*.md")):
            text = md.read_text(encoding="utf-8")
            is_registry = md.name == "registry-79.md"
            is_packages_skill = (md.name == "SKILL.md"
                                 and md.parent.name == "zepa-packages")
            if is_registry:
                packages.update(re.findall(
                    r"(?m)^- `([a-z0-9_-]+)` \d+\.\d+\.\d+", text))
            # Calls in ```zepa blocks, minus names defined in the block.
            for block in re.findall(r"```zepa\n(.*?)```", text, re.S):
                stripped = strip_strings_comments(block)
                plain, _ = called_names(stripped)
                callables.update(plain)
                callables.difference_update(defined_names(stripped))
            # Inline code spans (fenced blocks removed first).
            inline = re.sub(r"```.*?```", "", text, flags=re.S)
            for span in re.findall(r"`([^`]+)`", inline):
                callables.update(re.findall(
                    r"\b([a-z_][a-z0-9_]*)\s*\(", span))
                if is_registry or is_packages_skill:
                    # Package names document imports, not callables.
                    continue
                compact = re.sub(r"\s+", "", span)
                if re.fullmatch(r"[a-z_][a-z0-9_]*", compact):
                    callables.add(compact)
                elif re.fullmatch(
                        r"[a-z_][a-z0-9_]*(/[a-z_][a-z0-9_]*)+", compact):
                    callables.update(compact.split("/"))
    callables -= KEYWORDS | NEGATED_EXAMPLES | TYPE_NAMES
    _documented_cache = (callables, packages)
    return _documented_cache


def analyze_invented(path):
    """Invented-API scan of one .zp file (no compiler needed)."""
    src = Path(path).read_text(encoding="utf-8")
    callables, packages = documented_names()
    defined = defined_names(strip_strings_comments(src))
    plain, method = called_names(strip_strings_comments(src))
    invented = []
    occurrences = 0
    for name in plain:
        if name in KEYWORDS or name in defined or name in callables:
            continue
        occurrences += 1
        if name not in invented:
            invented.append(name)
    for name in method:
        if name in defined:
            continue
        occurrences += 1
        label = "." + name
        if label not in invented:
            invented.append(label)
    invented_imports = []
    for mod in re.findall(r'\bimport\s+"([^"]+)"', src):
        top = mod.split("/")[0]
        if "/" not in mod and packages and top not in packages:
            if top not in invented_imports:
                invented_imports.append(top)
    return {
        "invented_api_count": len(invented),
        "invented_api_names": sorted(invented),
        "invented_api_occurrences": occurrences,
        "invented_imports": sorted(invented_imports),
        "version_gated_calls": sorted(set(plain) & VERSION_GATED),
    }


def check_file(zepa, path):
    """Return dict with status pass/fail/unverified and diagnostics."""
    invented = analyze_invented(path)
    if not zepa:
        return {"file": str(path), "status": "unverified",
                "reason": "no zepa binary found (PATH or --zepa)",
                "diagnostics": [], "diagnostic_count_proxy": None,
                **invented}
    proc = subprocess.run([zepa, "check", "--json", str(path)],
                          capture_output=True, text=True, timeout=120)
    diagnostics = []
    ok = None
    try:
        payload = json.loads(proc.stdout)
        ok = bool(payload.get("ok"))
        diagnostics = payload.get("diagnostics", [])
    except (ValueError, AttributeError):
        ok = proc.returncode == 0
    return {"file": str(path),
            "status": "pass" if ok else "fail",
            "exit_code": proc.returncode,
            "diagnostics": diagnostics,
            "diagnostic_count_proxy": len(diagnostics),
            **invented}


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--list", action="store_true", help="list the 20 tasks")
    ap.add_argument("--file", help="score one produced .zp file")
    ap.add_argument("--results", help="directory of <task-id>.zp files")
    ap.add_argument("--zepa", help="path to zepa binary (default: PATH)")
    ap.add_argument("--json", action="store_true", help="machine-readable output")
    args = ap.parse_args(argv)

    tasks = load_tasks()
    if args.list:
        for t in tasks:
            print(f"{t['id']} [{t['category']}] {t['prompt']}")
        print(f"{len(tasks)} tasks")
        return 0
    if bool(args.file) == bool(args.results):
        ap.print_usage(sys.stderr)
        print("error: give exactly one of --file or --results (or --list)",
              file=sys.stderr)
        return 2

    zepa = args.zepa or shutil.which("zepa")
    zepa_version = None
    if zepa:
        try:
            proc = subprocess.run([zepa, "--version"], capture_output=True,
                                  text=True, timeout=30)
            zepa_version = (proc.stdout or proc.stderr).strip() or None
        except (OSError, subprocess.TimeoutExpired):
            zepa_version = None
    results = []
    if args.file:
        path = Path(args.file)
        if not path.is_file():
            print(f"error: {path} does not exist", file=sys.stderr)
            return 2
        results.append({"task": path.stem, **check_file(zepa, path)})
    else:
        results_dir = Path(args.results)
        for t in tasks:
            path = results_dir / f"{t['id']}.zp"
            if not path.is_file():
                results.append({"task": t["id"], "file": str(path),
                                "status": "missing", "diagnostics": [],
                                "diagnostic_count_proxy": None,
                                "invented_api_count": None,
                                "invented_api_names": [],
                                "invented_api_occurrences": None,
                                "invented_imports": [],
                                "version_gated_calls": []})
            else:
                results.append({"task": t["id"], **check_file(zepa, path)})

    counts = {}
    for r in results:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    attempted = counts.get("pass", 0) + counts.get("fail", 0)
    scored = [r for r in results if r["invented_api_count"] is not None]
    invented_total = sum(r["invented_api_count"] for r in scored)
    invented_unique = sorted({n for r in scored
                              for n in r["invented_api_names"]})
    summary = {
        "total_tasks": len(tasks),
        "scored_files": len(results),
        "counts": counts,
        "pass_rate_of_attempted": (counts.get("pass", 0) / attempted
                                   if attempted else None),
        # Sum of per-file distinct invented names; unique list alongside.
        "invented_api_count": invented_total,
        "invented_api_unique_names": invented_unique,
        "invented_api_files_with_invented": sum(
            1 for r in scored if r["invented_api_count"]),
        "invented_api_note": "distinct called names per file not "
                             "documented in skills/ (name-level lower "
                             "bound; see module docstring)",
        "zepa_binary": zepa,
        "zepa_version": zepa_version,
        "results": results,
    }
    if args.json:
        print(json.dumps(summary, indent=2))
    else:
        for r in results:
            extra = ""
            if r["status"] == "fail":
                codes = [d.get("code", "?") for d in r["diagnostics"]
                         if isinstance(d, dict)]
                extra = f" diagnostics={r['diagnostic_count_proxy']} codes={codes}"
            elif r["status"] == "unverified":
                extra = f" ({r['reason']})"
            if r["invented_api_count"]:
                extra += (f" invented={r['invented_api_count']} "
                          f"{r['invented_api_names']}")
            if r["invented_imports"]:
                extra += f" invented_imports={r['invented_imports']}"
            if r["version_gated_calls"]:
                extra += f" version_gated={r['version_gated_calls']}"
            print(f"{r['task']}: {r['status'].upper()}{extra}")
        rate = summary["pass_rate_of_attempted"]
        print(f"pass {counts.get('pass', 0)}/{attempted} attempted"
              + (f" ({rate:.0%})" if rate is not None else "")
              + f", missing {counts.get('missing', 0)}"
              + f", unverified {counts.get('unverified', 0)}")
        print(f"invented_api_count: {invented_total} "
              f"(per-file distinct names summed; "
              f"{len(invented_unique)} unique {invented_unique}; "
              f"{summary['invented_api_files_with_invented']} file(s) affected)")
        print(f"compiler: {zepa_version or 'unknown'} ({zepa})")
    if counts.get("unverified"):
        return 3
    if counts.get("fail") or counts.get("missing"):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
