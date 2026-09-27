# Wave 6 Generation Evidence

## Base
Wave 6 was constructed from the corrected full Wave 5 archive that the development machine subsequently reported as `VERIFY: PASS`.

Wave 5 closure evidence supplied by the user:
- focused Wave 5 ownership regression gate passed;
- complete `./scripts/verify.sh` passed;
- therefore Wave 5 is CLOSED.

Exact Wave 5 corrected archive used as the Wave 6 source base:

```text
d41e94498e30c927249e3860baf664f796b6be0907c8fef0e2a6007e27be528e  Superior-MI-Builder-Wave5-Corrected.zip
```

The generation environment does not provide Rust/Cargo. Rust closure remains a development-machine gate.

## Architecture comparisons made before implementation

### Simulation placement
- Put simulation in `smi-compiler`: rejected because it would violate the frozen `smi-compiler -> smi-runtime` prohibition.
- Put compiler-only discovery/proposal in `smi-compiler` and orchestration in `smi-cli`: selected because CLI already owns the integration dependency surface.

### Agent transport
- Add a persistent builder database/second registry: rejected as a duplicate authority.
- Use a versioned transport bundle that reconstructs existing authorities: selected for R1.
- Resolve `ModuleRef` to whatever manifest is currently registered at compose time: rejected because it discards content-pinned identity.
- Carry exact `ModuleKey` values from catalog discovery through composition: selected.

### Capability absence
- Fall back to source generation: rejected because it defeats the registry/toolsmith architecture.
- Return typed toolsmith reasons for missing definition/contract/provider: selected.

### Simulation effects
- Reuse an arbitrary operational EffectHost: rejected because simulation would gain hidden real-world authority.
- Always use `RejectEffects` in the AI simulation surface: selected.

## Added falsification targets
- registry insertion-order independent catalog results;
- bounded/truncated catalog retrieval;
- missing capability definition -> toolsmith;
- missing capability contract -> toolsmith;
- no provider module -> toolsmith;
- stale GraphDelta rejection remains unchanged;
- semantically invalid but structurally applicable candidate is reported by `VerifyDelta` and refused by `ApplyVerifiedDelta`;
- bundle duplicate definitions rejected;
- bundle artifact digest/size mismatch rejected;
- unsupported bundle and request schemas rejected;
- unknown agent command fields rejected instead of silently ignored;
- semantic module match with wrong manifest digest rejected by the canonical construction owner;
- external-effect simulation rejected;
- typed state seeds preserve per-instance state and duplicate seeds are rejected;
- JSON subprocess builder lifecycle catalog -> compose -> verify -> simulate -> apply works without source editing.

## Static generation checks
Final packaging audit: PASS.

```bash
python3 scripts/check_architecture.py
bash -n scripts/*.sh
python3 -m py_compile scripts/check_architecture.py
```

Additional source audit results:
- exactly one active plan: PASS;
- no `.rej`/`.orig` patch debris: PASS;
- no `smi-compiler -> smi-runtime` dependency: PASS;
- no AI Builder symbols in `smi-runtime` source: PASS;
- exact `ModuleKey` composition request guard: PASS;
- no Rust-2024 let-chain syntax: PASS;
- TOML/Cargo.lock structural parse: PASS;
- warning-suppression annotations added by Wave 6: NONE;
- large catalog payload variants are boxed without changing wire semantics;
- request/response tagged enums reject unknown fields under their declared schema;
- exact package-source hashes recorded in `WAVE-6-SOURCE-SHA256.txt`;
- new contract/ADR/status/handoff agree: PASS.

Rust/Cargo are not available in the generation environment, so these static results do not replace the development-machine Clippy/test gate.

## Machine acceptance gate

```bash
cargo fmt --all
./scripts/verify.sh
```

Do not close Wave 6 unless the Rust-enabled development machine reports `VERIFY: PASS`.

## Post-machine-gate correction
The first WolfCat qualification attempt reached Clippy and failed on `wire::execute_request` (`too_many_lines`, 145/100). The architecture gate had passed. This confirmed a recurring process asymmetry: generation-side checks were not strong enough to model the consuming Rust gate.

The correction is recorded in `WAVE-6-FAILURE-001.md`. In addition to splitting the transport dispatcher at responsibility boundaries, the repository now:
- pins Rust 1.98.1 exactly;
- routes local verification and CI through `scripts/pre-submit.sh`;
- runs tested Rust-free static preflight before Cargo;
- rejects unapproved lint suppressions and known edition/source-shape hazards;
- uses DRAFT/CANDIDATE/QUALIFIED artifact states so a noncompiled archive is never described as release-ready.

Generation-side correction checks pass, including a negative replay where the new static preflight rejects the exact failing `execute.rs` captured by WolfCat. Rust closure still requires WolfCat `VERIFY: PASS` on the corrected candidate.
