#!/bin/sh
# Protocol smoke test for zepa-mcp (no Python). Usage: scripts/smoke.sh [binary]
set -eu
BIN="${1:-target/debug/zepa-mcp}"
OUT=$(printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"server/discover","params":{}}' \
  '{"jsonrpc":"2.0","method":"notifications/initialized"}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"zepa_search_packages","arguments":{"query":"json"}}}' \
  '{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"zepa_example","arguments":{"name":"hello"}}}' \
  '{"jsonrpc":"2.0","id":5,"method":"resources/read","params":{"uri":"zepa://docs/web-limits"}}' \
  '{"jsonrpc":"2.0","id":6,"method":"prompts/get","params":{"name":"new-zepa-app","arguments":{"name":"demo"}}}' \
  | "$BIN" 2>/dev/null)
echo "$OUT"
for needle in '"id":1' '2026-07-28' 'zepa_check' '"id":3' 'Hello' 'v2.15' 'zepa_doctor'; do
  echo "$OUT" | grep -q "$needle" || { echo "SMOKE FAIL: missing $needle" >&2; exit 1; }
done
if echo "$OUT" | grep -q 'zepa_run'; then echo "SMOKE FAIL: run tool present" >&2; exit 1; fi
echo "SMOKE OK"
