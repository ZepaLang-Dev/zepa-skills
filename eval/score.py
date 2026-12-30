#!/usr/bin/env python3
"""Score eval outputs with the real compiler (stdlib only).

For each produced .zp file, runs `zepa check --json <file>` and
reports pass/fail plus diagnostics. Honest limits:

  - If no `zepa` binary is available, results are reported as
    UNVERIFIED, never as passes.
  - "Invented API" count is NOT measured by this script: that needs a
    reference list of real builtins/packages to diff against. It is
    reported as null with a note. Diagnostic count is reported as a
    labelled proxy only.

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
import shutil
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def load_tasks():
    data = json.loads((HERE / "tasks.json").read_text(encoding="utf-8"))
    return data["tasks"]


def check_file(zepa, path):
    """Return dict with status pass/fail/unverified and diagnostics."""
    if not zepa:
        return {"file": str(path), "status": "unverified",
                "reason": "no zepa binary found (PATH or --zepa)",
                "diagnostics": [], "diagnostic_count_proxy": None,
                "invented_api_count": None,
                "invented_api_note": "not measured: needs a reference "
                                     "builtin/package list to diff against"}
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
            "invented_api_count": None,
            "invented_api_note": "not measured: needs a reference "
                                 "builtin/package list to diff against"}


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
                                "invented_api_note": "not attempted"})
            else:
                results.append({"task": t["id"], **check_file(zepa, path)})

    counts = {}
    for r in results:
        counts[r["status"]] = counts.get(r["status"], 0) + 1
    attempted = counts.get("pass", 0) + counts.get("fail", 0)
    summary = {
        "total_tasks": len(tasks),
        "scored_files": len(results),
        "counts": counts,
        "pass_rate_of_attempted": (counts.get("pass", 0) / attempted
                                   if attempted else None),
        "invented_api_count": None,
        "invented_api_note": "placeholder: not measured by this script; "
                             "diagnostic_count_proxy is a proxy only",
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
            print(f"{r['task']}: {r['status'].upper()}{extra}")
        rate = summary["pass_rate_of_attempted"]
        print(f"pass {counts.get('pass', 0)}/{attempted} attempted"
              + (f" ({rate:.0%})" if rate is not None else "")
              + f", missing {counts.get('missing', 0)}"
              + f", unverified {counts.get('unverified', 0)}")
        print("invented_api_count: not measured (placeholder); "
              "diagnostic count is a proxy only")
        print(f"compiler: {zepa_version or 'unknown'} ({zepa})")
    if counts.get("unverified"):
        return 3
    if counts.get("fail") or counts.get("missing"):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
