#!/usr/bin/env bash
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
OUT_DIR="${TMPDIR:-/tmp}/smi-builder-wave7-evidence-${STAMP}"
ZIP_PATH="${HOME}/Downloads/Superior-MI-Builder-Wave7-Evidence-${STAMP}.zip"
SOURCE_DIR="$OUT_DIR/source"

mkdir -p "$OUT_DIR" "$SOURCE_DIR" "$(dirname "$ZIP_PATH")"
cd "$ROOT"

{
  printf 'Superior MI Builder Wave 7 R1 qualification evidence\n'
  printf 'UTC: %s\n' "$STAMP"
  printf 'PWD: %s\n' "$ROOT"
  command -v cargo || true
  cargo --version 2>/dev/null || true
  rustc --version 2>/dev/null || true
} > "$OUT_DIR/environment.txt"

set +e
./scripts/qualify-r1.sh > "$OUT_DIR/qualification.log" 2>&1
VERIFY_STATUS=$?
set -e
printf '%s\n' "$VERIFY_STATUS" > "$OUT_DIR/qualification.exit-code"

# Preserve exact reviewable source bytes, not just filenames. Exclude build/VCS internals only.
for path in \
  AGENTS.md ARCHITECTURE.md README.md Cargo.toml Cargo.lock rust-toolchain.toml \
  crates scripts docs patterns examples skills .github; do
  if [[ -e "$path" ]]; then
    cp -a --parents "$path" "$SOURCE_DIR/"
  fi
done
find "$SOURCE_DIR" -type d -name __pycache__ -prune -exec rm -rf {} + 2>/dev/null || true
(
  cd "$SOURCE_DIR"
  find . -type f -print0 | sort -z | xargs -0 -r sha256sum
) > "$OUT_DIR/source-sha256.txt"

if command -v git >/dev/null 2>&1 && git rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  git rev-parse HEAD > "$OUT_DIR/git-head.txt" 2>/dev/null || true
  git status --short > "$OUT_DIR/git-status.txt" 2>/dev/null || true
  git diff --no-ext-diff > "$OUT_DIR/git-diff.patch" 2>/dev/null || true
  git diff --cached --no-ext-diff > "$OUT_DIR/git-diff-cached.patch" 2>/dev/null || true
fi

if ! command -v zip >/dev/null 2>&1; then
  printf 'zip is not installed; evidence remains at %s\n' "$OUT_DIR" >&2
  exit 2
fi

(
  cd "$OUT_DIR"
  zip -qr "$ZIP_PATH" .
)

printf 'Evidence: %s\n' "$ZIP_PATH"
printf 'R1 qualification exit code: %s\n' "$VERIFY_STATUS"
exit "$VERIFY_STATUS"
