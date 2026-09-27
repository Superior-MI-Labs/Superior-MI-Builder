# Root-Cause Bug-Fix Protocol

## Purpose
A failure is evidence about a violated invariant. The goal is to repair the invariant at its canonical owner and prove the diagnosis, not merely make the immediate error disappear.

## 1. Freeze the exact failing state
Before editing:
- run the failing command on the current tree;
- record `git status --short` and `git rev-parse HEAD` when available;
- capture the exact compiler/test output;
- inspect the exact referenced source, not a remembered or previously generated version;
- hash files that will be changed when handoff across agents is likely.

A patch reject, unexpected fuzz/offset, or missing expected symbol is evidence that context is stale. Stop and re-orient instead of forcing the patch.

## 2. Locate the canonical owner
Ask which contract actually failed. Examples:
- an identity type owns its representation;
- System IR owns composition;
- `DefinitionRegistry` owns immutable definitions;
- the compiler owns verification/lowering;
- the runtime owns execution state;
- an effect host owns external interaction.

Fixing a caller to work around a missing owner-level contract is normally a smell.

## 3. Falsify the diagnosis before coding
Write down:
- observed failure;
- violated invariant;
- likely root cause;
- at least one competing explanation;
- the evidence that distinguishes them.

For architecture-significant changes compare at least two implementation approaches before choosing.

## 4. Design proof tests
Every bug fix requires tests proportional to the failure:
- **Regression:** reproduces the original defect or missing contract.
- **Edge/negative:** exercises nearby cases that would fail if the diagnosis is incomplete.
- **Invariant:** proves the owning abstraction still preserves its architectural rule.
- **Determinism/replay:** required when ordering, identity, serialization, state, or evidence is involved.

When the project cannot compile far enough to execute a high-level regression test, put the test at the lowest owning layer that can express the contract. The workspace compile/clippy gate then proves downstream call sites integrate with it.

## 5. Implement at the owner
Do not use the following as substitutes for a root fix:
- warning/lint suppression;
- weakening validation;
- changing Rust edition/toolchain solely to accept accidental syntax;
- debug formatting where a stable identity contract is required;
- duplicate registries/state owners/write paths;
- compatibility shims with no bounded removal plan;
- arbitrary default/provider selection that hides ambiguity.

A small API addition is valid when the missing API is the actual invariant gap and its semantics are explicit and tested.

## 6. Verification ladder
Run in this order when applicable:
1. the new regression/edge tests;
2. affected crate/package tests;
3. formatting;
4. clippy/lints with warnings denied;
5. architecture checks;
6. full `./scripts/verify.sh`.

Do not report a bug fixed because only the original compiler line disappeared. A new downstream failure means the investigation continues.

## 7. Handoff for AI agents
Context windows are not authority. Repository artifacts are.

A handoff should contain:
- current failing/passing command;
- exact root-cause statement;
- files changed and hashes when useful;
- tests added and what each falsifies;
- unresolved uncertainty;
- next exact gate.

Use `scripts/collect-failure-evidence.sh` after failures. It intentionally captures compiler-referenced source files and hashes rather than relying on chat transcripts or dumping every file into context.
