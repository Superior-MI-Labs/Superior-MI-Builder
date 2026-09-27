# Wave 7 Generation Evidence

## Base provenance
Wave 7 was built from the exact `Superior-MI-Builder-Wave6-Format-Corrected-Candidate.zip` (SHA-256 `3c719dae9878d1e3924e893ed2bb95ff30040cf420f612d1f421d2cff5b369c6`) that the development machine subsequently reported as `VERIFY: PASS`. Wave 6 is therefore CLOSED and those candidate bytes are the semantic base of the final wave.

## Qualification finding
The clean-room R1 endpoint required a real bounded queue. The Wave 4 Core operation set could store a structural list but could not modify one or enforce a capacity. Treating a counter or opaque module name as a queue would have falsified the release claim.

ADR 0015 therefore adds the smallest endpoint-driven executable primitive: `ListPushBoundedDropOldest` over existing `List<T>` values. The Core-module document schema advances to v2 because executable semantics changed.

## Added destructive evidence
- 2,000-step seeded GraphDelta history with atomic failure, canonical round-trip, stale-revision behavior, and registry insertion-order parity.
- clean-room R1 proof through the public Builder transport: catalog, three-stage stateful pipeline, bounded overflow, verified apply, explicit effect instance, safe-simulation rejection, persistent reference execution, effect-host fault receipt, and ToolsmithRequired result.
- authority audit for single registry/graph/builder owners, crate dependency separation, private-clone GraphDelta application, side-effect-free AI simulation, approved Clippy-suppression set, patch hygiene, and no Wave 8.
- repeatability runs for destructive suites.
- release-mode timing baseline as non-normative performance evidence.

## Generation-side static qualification
Before packaging, the candidate passed the checks available without Rust:
- preflight checker regression tests;
- `scripts/pre_submit_static.py`;
- architecture dependency check;
- Wave 7 authority/fresh-agent-handoff audit;
- shell and Python syntax checks;
- Cargo TOML and CI YAML parsing;
- patch/generated-debris rejection;
- package source SHA-256 manifest generation.

The generation environment has no Rust toolchain and cannot reach `static.rust-lang.org`, so these checks cannot substitute for rustfmt, compilation, Clippy, tests, or rustdoc.

## Generation-environment gate
The generation environment still lacks the pinned Rust compiler. The candidate is therefore **CANDIDATE**, not QUALIFIED, even when static checks pass. The authoritative final command is:

```bash
./scripts/qualify-r1.sh
```

Only the development-machine result may close Wave 7 and establish the Builder R1 release checkpoint.

## Qualification correction 001
The first development-machine R1 qualification attempt passed bootstrap, static preflight, and architecture checks, then stopped at `cargo fmt --all --check`. The pinned formatter reported five formatting regions across four Wave 7 files. Those exact formatter deltas were replayed onto the exact candidate tree without intentional semantic changes. See `docs/verification/WAVE-7-FAILURE-001.md`.

The corrected archive remains **CANDIDATE** until the full `./scripts/qualify-r1.sh` gate passes on the extracted bytes without pre-gate source mutation.
## Qualification correction 002
The second development-machine qualification attempt did not reach Rust qualification because the ZIP stored all `scripts/*.sh` entrypoints as mode `0644`. Direct execution therefore failed with `Permission denied`. This exposed a package-metadata gap: content hashes alone were insufficient to prove an operationally faithful archive. The corrected candidate restores executable modes, makes the architecture gate reject non-executable shell entrypoints, and requires a fresh-extraction archive-mode audit before handoff. See `docs/verification/WAVE-7-FAILURE-002.md`.

## Qualification correction 003
The third development-machine qualification attempt passed bootstrap, static preflight, architecture validation, rustfmt, and all-target compilation, then Clippy rejected the clean-room `wire_request` helper because `BuilderRequestDocument` was passed by value while only borrowed. The helper now borrows the request, all Wave 7 call sites pass request temporaries by reference, every other new Wave 7 helper parameter was manually audited for real ownership consumption, and the static preflight now contains a regression rule/test for this agent-wire ownership class. See `docs/verification/WAVE-7-FAILURE-003.md`.
