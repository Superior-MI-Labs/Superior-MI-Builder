#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

export PYTHONDONTWRITEBYTECODE=1

python3 -m unittest discover -s scripts/tests -p 'test_*.py'
python3 scripts/pre_submit_static.py
python3 scripts/check_architecture.py

for command in rustc cargo; do
  if ! command -v "$command" >/dev/null 2>&1; then
    printf 'PRE-SUBMIT: BLOCKED - required command not available: %s\n' "$command" >&2
    printf 'A release artifact is not qualified until this gate runs on a Rust-enabled machine.\n' >&2
    exit 2
  fi
done

EXPECTED="$(python3 - <<'PY'
from pathlib import Path
import tomllib
with Path('rust-toolchain.toml').open('rb') as handle:
    print(tomllib.load(handle)['toolchain']['channel'])
PY
)"
ACTUAL="$(rustc --version | awk '{print $2}')"
if [[ "$ACTUAL" != "$EXPECTED" ]]; then
  printf 'PRE-SUBMIT: FAIL - rustc %s does not match pinned toolchain %s\n' "$ACTUAL" "$EXPECTED" >&2
  exit 1
fi

printf 'Toolchain: rustc %s; %s\n' "$ACTUAL" "$(cargo --version)"

cargo metadata --no-deps --format-version 1 >/dev/null
cargo fmt --all --check
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --all-targets
RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps

if command -v git >/dev/null 2>&1 && git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git diff --check
fi

printf '\nPRE-SUBMIT: PASS\n'
