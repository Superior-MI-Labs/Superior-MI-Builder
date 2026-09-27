# Wave 7 Qualification Failure 002 - Archive Execute-Bit Loss

## Failure
The second Wave 7 qualification candidate extracted successfully, but direct execution of `./scripts/bootstrap-check.sh` and `./scripts/qualify-r1.sh` failed with `Permission denied`. Qualification never entered the repository gates.

## Root cause
The candidate ZIP stored every `scripts/*.sh` member with mode `0644`. The archive therefore preserved script contents but lost the executable metadata that is part of the repository's operational contract. This was a packaging defect, not a Rust, architecture, or runtime defect.

## Correction
- restore executable mode on all `scripts/*.sh` entrypoints;
- make `scripts/check_architecture.py` reject any non-executable shell entrypoint;
- require archive-mode and fresh-extraction permission audits in the release protocol;
- package the corrected candidate with a mode-preserving ZIP tool and verify the archive metadata before handoff.

## Regression proof
A corrected package is acceptable only when:
1. source-tree `scripts/*.sh` files have at least one execute bit;
2. ZIP metadata records those entries as executable;
3. a fresh extraction preserves executable mode;
4. `python3 scripts/check_architecture.py` passes on the extracted tree; and
5. the unchanged candidate proceeds into `./scripts/qualify-r1.sh` without a permission repair step.
