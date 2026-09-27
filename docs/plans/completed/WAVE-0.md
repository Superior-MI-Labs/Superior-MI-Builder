# Wave 0 - Architecture & Agent Foundation

## Objective
Create a repository that is self-orienting for future coding agents and mechanically protects the first architectural boundaries before semantic implementation begins.

## Scope
- Rust workspace with four crates.
- Short navigational `AGENTS.md`.
- R1 architecture definition.
- ADR process and initial decisions.
- Current-state and active-plan system.
- Project-local agent skills.
- CI and local verification scripts.
- Minimal cross-crate smoke path proving allowed dependency direction.

## Explicit non-scope
Do not implement System IR schema, GraphDelta semantics, verifier algorithms, registry, resolver, dialect lowering, state runtime, effects runtime, or external integrations in Wave 0.

## Acceptance gate
1. Workspace builds on stable Rust.
2. Tests pass.
3. Clippy passes with warnings denied.
4. Architecture dependency check passes.
5. No workspace dependency violates `AGENTS.md`.
6. A fresh agent can state the current architectural authorities and next wave using repository files only.

## Handoff rule
Do not begin Wave 1 until this gate is green. If code changes are needed to close Wave 0, keep them minimal and update `docs/status/CURRENT.md`.
