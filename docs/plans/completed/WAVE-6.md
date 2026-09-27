# Wave 6 - AI Builder Surface

## Objective
Expose a bounded machine-facing interface that lets AI agents discover registered building blocks, propose ordinary GraphDelta changes, verify/simulate them, apply only verified candidates, and explicitly stop at a toolsmith boundary when required capability semantics or implementations do not exist.

## Architecture decisions
- The builder surface is orchestration, not a new structural/definition authority.
- `smi-ir` gains read-only DefinitionRegistry iterators only.
- Pure catalog/capability/proposal/candidate-verification functions live in `smi-compiler`.
- Cross compiler/runtime simulation orchestration lives in `smi-cli`; compiler/runtime dependency rules do not change.
- Catalog retrieval is deterministic canonical-prefix search with a hard 256-result bound. No fuzzy/learned ranking enters R1.
- Toolsmith detection distinguishes missing capability definition, missing capability contract, and missing provider module.
- JSON `BuilderBundle` is transport only; it reconstructs DefinitionRegistry/SystemGraph and validates artifact bytes before use.
- Composition requests carry exact `ModuleKey` values from catalog discovery; semantic-version-only module selection is not accepted.
- Simulation uses the existing reference compiler/runtime and always `RejectEffects`.
- Applying through the AI surface requires semantic verification after GraphDelta application.

## Implementation packages
1. Read-only canonical registry iteration in `smi-ir`.
2. `smi-compiler::builder` catalog, capability/toolsmith, recipe dispatch, and candidate inspection.
3. `smi-cli::AgentBuilder` safe verify/apply/simulate orchestration.
4. Versioned JSON bundle/request/response protocol and `smi-cli builder` subprocess surface.
5. Structured verifier messages for machine-facing diagnostics.
6. Adversarial tests for transport identity, deterministic catalog behavior, stale deltas, missing semantic closure/providers, side-effect rejection, and external CLI use.
7. AI Builder contract, ADR, status/handoff, and Wave 6 evidence tooling.

## Acceptance gate
1. Registry catalog results are deterministic across definition insertion order and bounded with explicit truncation.
2. A missing capability definition returns `ToolsmithRequired` rather than a fabricated primitive/module.
3. A capability whose contract is missing returns a distinct toolsmith result.
4. A defined capability with no provider module returns a distinct toolsmith result.
5. Agent construction can invoke all qualified Wave 5 recipes but produces only ordinary GraphDelta.
6. Candidate verification uses GraphDelta apply + canonical verifier; stale revisions remain rejected, and semantically invalid candidates cannot pass `ApplyVerifiedDelta`.
7. Verified apply returns a new ordinary SystemGraph/bundle and never mutates/rebases the base implicitly.
8. Reference simulation returns outputs/state/trace for pure/state-local candidates and rejects real external effects.
9. Bundle loading rejects duplicate definitions, artifact identity mismatch, unsupported schema, and structurally invalid graphs; request decoding rejects unknown command fields.
10. A subprocess integration test drives `smi-cli builder` through catalog -> compose -> verify -> simulate -> apply using JSON files without editing/recompiling source.
11. A semantic module match with the wrong manifest digest is rejected rather than re-resolved to another `ModuleKey`.
12. Pattern/builder protocol symbols do not leak into `smi-runtime` execution semantics.
13. Dependency architecture remains unchanged.
14. `./scripts/verify.sh` passes on the Rust-enabled development machine.

## Non-scope
- automatic source/toolsmith generation;
- generic pattern DSL;
- learned/fuzzy retrieval or provider ranking;
- automatic rebase/merge of stale GraphDelta;
- real-effect simulation/execution through the AI builder protocol;
- network/RPC service;
- persistent builder database;
- Wave 7 destructive release qualification.

## Handoff after PASS
Wave 7 should attack the full R1 proof target with fuzz/property tests, fault injection, replay, performance baselines, architecture audit, and a clean-room fresh-agent scenario that composes a persistent event-processing program, adds fallback logging and a bounded queue through GraphDelta, verifies/executes it, and correctly requests toolsmith work for an unavailable primitive.
