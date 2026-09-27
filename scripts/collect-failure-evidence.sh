#!/usr/bin/env bash
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
STAMP="$(date -u +%Y%m%dT%H%M%SZ)"
OUT_DIR="${TMPDIR:-/tmp}/smi-builder-failure-evidence-${STAMP}"
ZIP_PATH="${HOME}/Downloads/Superior-MI-Builder-Failure-Evidence-${STAMP}.zip"
MAX_REFERENCED_FILES=24

mkdir -p "$OUT_DIR" "$OUT_DIR/failure-sources" "$(dirname "$ZIP_PATH")"
cd "$ROOT"

{
  printf 'Superior MI Builder failure evidence\n'
  printf 'UTC: %s\n' "$STAMP"
  printf 'PWD: %s\n' "$ROOT"
  command -v cargo || true
  cargo --version 2>/dev/null || true
  rustc --version 2>/dev/null || true
  git --version 2>/dev/null || true
} > "$OUT_DIR/environment.txt"

GATE=(./scripts/verify.sh)
if [[ -f docs/plans/active/WAVE-7.md && -x ./scripts/qualify-r1.sh ]]; then
  GATE=(./scripts/qualify-r1.sh)
fi
printf '%s\n' "${GATE[*]}" > "$OUT_DIR/gate-command.txt"

set +e
"${GATE[@]}" > "$OUT_DIR/verify.log" 2>&1
VERIFY_STATUS=$?
set -e
printf '%s\n' "$VERIFY_STATUS" > "$OUT_DIR/verify.exit-code"

find . -type f \( -name '*.rej' -o -name '*.orig' \) -print | sort > "$OUT_DIR/patch-debris.txt"

for file in AGENTS.md ARCHITECTURE.md Cargo.toml rust-toolchain.toml docs/status/CURRENT.md scripts/pre-submit.sh scripts/pre_submit_static.py; do
  if [[ -f "$file" ]]; then
    mkdir -p "$OUT_DIR/$(dirname "$file")"
    cp "$file" "$OUT_DIR/$file"
  fi
done

find crates -type f \( -name '*.rs' -o -name Cargo.toml \) -print0 \
  | sort -z \
  | xargs -0 -r sha256sum > "$OUT_DIR/source-sha256.txt"

# Rust diagnostics use: "--> relative/path.rs:line:column". Capture only repository-local files,
# cap the count, and preserve relative paths so another agent sees the exact failing source.
{
  grep -E '^[[:space:]]*--> [^:]+:[0-9]+:[0-9]+' "$OUT_DIR/verify.log" \
    | sed -E 's/^[[:space:]]*--> ([^:]+):[0-9]+:[0-9]+.*/\1/' || true
  grep -E '^- (crates|scripts|docs)/[^:]+:[0-9]+:' "$OUT_DIR/verify.log" \
    | sed -E 's/^- ((crates|scripts|docs)\/[^:]+):[0-9]+:.*/\1/' || true
} | sort -u | head -n "$MAX_REFERENCED_FILES" > "$OUT_DIR/compiler-referenced-files.txt"

while IFS= read -r rel; do
  [[ -z "$rel" ]] && continue
  case "$rel" in
    crates/*|scripts/*|docs/*|AGENTS.md|ARCHITECTURE.md|Cargo.toml|rust-toolchain.toml) ;;
    *) continue ;;
  esac
  if [[ -f "$rel" ]]; then
    mkdir -p "$OUT_DIR/failure-sources/$(dirname "$rel")"
    cp "$rel" "$OUT_DIR/failure-sources/$rel"
  fi
done < "$OUT_DIR/compiler-referenced-files.txt"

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
printf 'VERIFY exit code: %s\n' "$VERIFY_STATUS"
exit "$VERIFY_STATUS"
