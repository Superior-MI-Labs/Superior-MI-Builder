#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

missing=0
for cmd in python3 cargo rustc; do
  if command -v "$cmd" >/dev/null 2>&1; then
    printf 'READY  %s: ' "$cmd"
    "$cmd" --version | head -n1
  else
    printf 'MISSING %s\n' "$cmd"
    missing=1
  fi
done

if [[ "$missing" -ne 0 ]]; then
  cat <<'EOF'

Install the repository-pinned Rust toolchain using your normal trusted bootstrap process, then rerun this check.
This repository intentionally does not silently install packages or request privilege.
EOF
  exit 1
fi

EXPECTED="$(python3 - <<'PY'
from pathlib import Path
import tomllib
with Path('rust-toolchain.toml').open('rb') as handle:
    print(tomllib.load(handle)['toolchain']['channel'])
PY
)"
ACTUAL="$(rustc --version | awk '{print $2}')"
if [[ "$ACTUAL" != "$EXPECTED" ]]; then
  printf 'MISMATCH rustc: expected %s, found %s\n' "$EXPECTED" "$ACTUAL" >&2
  exit 1
fi

printf 'READY  pinned Rust toolchain: %s\n' "$EXPECTED"
