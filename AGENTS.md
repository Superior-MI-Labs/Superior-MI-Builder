# AGENTS.md

## Mission
Build Superior MI Builder as a small, typed, verifiable construction substrate. Preserve one authority per responsibility, explicit state/effects, deterministic verification, progressive lowering, and evidence-gated evolution.

## Required reading order
1. `ARCHITECTURE.md`
2. `docs/status/CURRENT.md`
3. The one file in `docs/plans/active/`
4. Relevant ADRs under `docs/decisions/`

Do not rely on chat history when repository sources answer the question.

## Non-negotiable invariants
- System IR is the canonical structural definition.
- `DefinitionRegistry` is the one immutable definition catalog; do not add parallel semantic/module registries.
- Core IR is derived and never a second structural authority. Runtime executes only a compiled `CoreProgram`; it does not consult the registry or re-resolve System IR.
- Every actual mutable state cell has one canonical owner; module state is instance-local by named slot unless an explicit future shared-state contract says otherwise.
- External interactions are explicit effects/capabilities.
- Graph changes enter through validated `GraphDelta`; no ad-hoc mutation path.
- Resolver determinism must not hide arbitrary policy: infer a capability provider only when exactly one compatible active provider exists; ambiguity requires explicit SystemGraph binding.
- Compiler and runtime remain separate; neither may depend on the other.
- Reuse existing capabilities before adding new primitives.
- Patterns are graph generators, not runtime magic. Wave 5 concrete recipes live in `smi-compiler` and may produce only `GraphDelta`; do not persist pattern identity or add a second construction authority.
- Optimization may specialize derived execution artifacts, never fork semantic truth.
- New abstractions require evidence that existing ones cannot express the need cleanly.
- The workspace Rust edition is 2021 until an explicit architecture/toolchain decision changes it; do not use edition-gated newer syntax.
- A repository containing `.rej` or `.orig` patch debris is not a clean working state; resolve/archive it before verification or handoff.
- Builder R1 ends at Wave 7. Qualification failures repair the owning layer and rerun Wave 7; do not create a Wave 8 to hide an incomplete release.
- During destructive qualification, do not add a primitive unless an executable R1 proof demonstrates a real expressiveness gap. Record the alternatives, schema impact, and falsification tests in an ADR.

## Crate dependency rules
Allowed:
- `smi-compiler -> smi-ir`
- `smi-runtime -> smi-ir`
- `smi-cli -> smi-ir, smi-compiler, smi-runtime`

Forbidden:
- `smi-ir -> any workspace crate`
- `smi-compiler -> smi-runtime`
- `smi-runtime -> smi-compiler`

Run `python3 scripts/check_architecture.py` before finishing work.

## Work protocol
1. Read current state and active plan.
2. Inspect before editing. Search for an existing capability, contract, type, or owner.
3. Compare at least two implementation approaches for architecture-significant changes.
4. Prefer modifying/consolidating existing mechanisms over adding parallel ones.
5. Implement only the current bounded wave.
6. Add characterization tests before risky refactors.
7. Run `./scripts/verify.sh`. During Wave 7, also run `./scripts/qualify-r1.sh`; only that destructive gate can qualify Builder R1.
8. Update evidence, decisions if needed, the active plan, and `docs/status/CURRENT.md`.
9. Leave no undocumented architectural change.


## Root-cause bug-fix protocol
A bug fix is an evidence-backed falsification exercise, not a text substitution.

1. Reproduce the failure from the exact current tree and capture the command/output.
2. Inspect the owning type/module, relevant callers, and repository contracts before editing. Do not patch from chat snippets or an assumed prior tree.
3. State the violated invariant and compare at least two plausible fixes when the change affects an API or architectural boundary.
4. Add a regression test that fails for the diagnosed defect. Add edge/negative tests that would falsify the proposed explanation. If the repository cannot compile far enough to run the test, place the test at the owning lower layer and use compilation/clippy as part of the regression gate.
5. Fix the defect at its canonical owner. Do not suppress warnings, loosen verification, change language edition/toolchain, add parallel state, or introduce compatibility shims merely to make the symptom disappear.
6. Run the narrow test first, then the affected crate/package tests, then `./scripts/verify.sh`. A fix is not proven until all applicable gates pass.
7. If a patch applies with rejects, unexpected fuzz/offset, or stale context, stop. Re-read the exact target files and regenerate the change; do not continue as though the patch landed.
8. Record root cause, tests added, edge cases considered, and remaining uncertainty in the handoff/evidence.

For AI-agent work, prefer bounded evidence over chat memory. On verification failure run `./scripts/collect-failure-evidence.sh`; it captures the exact compiler-referenced source files, hashes, verification output, and repository state needed for the next agent without dumping the whole repository.


## Release qualification protocol
Executable handoffs use three explicit states:
- **DRAFT**: architecture or implementation is incomplete.
- **CANDIDATE**: implementation plus static preflight pass, but the exact Rust gate has not run.
- **QUALIFIED**: the exact pinned toolchain completed the applicable authoritative gate on the candidate bytes. Normal development artifacts use `./scripts/pre-submit.sh`; the Builder R1 release checkpoint additionally requires `./scripts/qualify-r1.sh`.

Rules:
1. Run `python3 -m unittest discover -s scripts/tests -p 'test_*.py'` and `python3 scripts/pre_submit_static.py` before handing off any Rust candidate.
2. `./scripts/pre-submit.sh` is the canonical release gate. It runs architecture checks, exact-toolchain validation, Cargo metadata, rustfmt, all-target cargo check, all-target Clippy with warnings denied, all-target tests, rustdoc warnings-as-errors, and `git diff --check` when Git is available.
3. Never call an artifact complete, frozen, final, release-ready, or qualified when Cargo/Clippy/tests could not run in the producing environment. Call it a **CANDIDATE** and state the missing gate plainly.
4. Keep the Rust toolchain pinned to an exact release. Do not use floating `stable` for qualification. Toolchain changes require an explicit repository change and a fresh full gate.
5. Static preflight is an early filter, not a compiler substitute. Its job is to catch recurring mechanical failures before the expensive gate: patch debris, edition-incompatible syntax, oversized functions, unapproved Clippy suppressions, and selected historical lint patterns.
6. Prefer small functions with one responsibility. Do not wait for Clippy's `too_many_lines` threshold before splitting orchestration code.
7. Helper signatures must reflect real ownership. Borrow immutable transport/configuration documents when the helper only reads or serializes them; claim ownership only when the value is genuinely consumed or transformed.
8. The packaged artifact must be byte-identical in file contents to the tree that was qualified and must preserve required filesystem metadata. Every `scripts/*.sh` entrypoint must remain executable after archive extraction. Audit archive modes before handoff; never require the user to repair permissions as part of normal installation. If packaging occurs after qualification, hash the package and do not edit its contents afterward.
9. See `docs/agent-workflow/RELEASE_QUALIFICATION.md` for the full ladder and failure taxonomy.

## Subagents
Use subagents only for independent bounded work. Good tasks: repository census, external research, test/fuzz design, adversarial review, documentation audit. Avoid parallel implementation against shared interfaces unless the interface is already frozen and touched files are disjoint. The root agent owns integration.

Recommended roles:
- Scout: read-only investigation and evidence collection.
- Implementer: one bounded implementation package.
- Falsifier: tests, edge cases, invariant attack; normally does not rewrite the implementation.

## Architecture-change protocol
An architecture-significant change must either:
- conform to an existing ADR and contracts; or
- add a new ADR explaining problem, alternatives, decision, consequences, migration, and falsification criteria.

Do not silently redefine terms in `ARCHITECTURE.md`.

## Definition of done
A task is not done until code, tests, diagnostics, documentation, and current-state handoff agree. If verification cannot run, record exactly why and do not report PASS.

## Shared coding practice

For coding and documentation maintenance, use the [Superior MI agent-assisted engineering standard](https://github.com/Superior-MI-Labs/.github/blob/main/docs/architecture/AGENT-CODING.md). Keep this repository's existing owner, verification and release gates; use focused context, reproducible acceptance evidence and exact-revision review.
