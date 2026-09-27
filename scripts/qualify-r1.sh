#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

./scripts/pre-submit.sh
python3 scripts/wave7_authority_audit.py

for pass in 1 2; do
  printf '\nWAVE7 deterministic repeatability pass %s/2\n' "$pass"
  cargo test -p smi-ir --test wave7_graph_histories
  cargo test -p smi-cli --test wave7_r1_proof
done

./scripts/wave7-performance-baseline.sh

printf '\nR1 QUALIFICATION: PASS\n'
printf 'Builder R1 has reached the planned Wave 7 release checkpoint.\n'
