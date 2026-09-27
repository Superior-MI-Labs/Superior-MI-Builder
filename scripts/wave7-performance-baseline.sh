#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

start_ns="$(date +%s%N)"
cargo test --release -p smi-ir --test wave7_graph_histories
history_end_ns="$(date +%s%N)"
cargo test --release -p smi-cli --test wave7_r1_proof
end_ns="$(date +%s%N)"

history_ms="$(( (history_end_ns - start_ns) / 1000000 ))"
proof_ms="$(( (end_ns - history_end_ns) / 1000000 ))"
total_ms="$(( (end_ns - start_ns) / 1000000 ))"

printf 'WAVE7 PERFORMANCE BASELINE\n'
printf 'graph_history_release_ms=%s\n' "$history_ms"
printf 'r1_proof_release_ms=%s\n' "$proof_ms"
printf 'total_release_ms=%s\n' "$total_ms"
printf 'NOTE: timing is qualification evidence, not a portable pass/fail threshold.\n'
