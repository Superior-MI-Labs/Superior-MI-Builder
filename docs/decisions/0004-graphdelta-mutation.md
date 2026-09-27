# ADR 0004: Structural Mutation Through GraphDelta

## Context
AI-driven and human-driven changes need concurrency safety, validation, auditability, and replay. Direct mutable graph APIs would permit bypass paths.

## Alternatives
1. Mutable graph object exposed to callers.
2. Arbitrary source editing followed by reconstruction.
3. Version-bound GraphDelta proposals validated before producing a new System IR revision.

## Decision
Plan one structural mutation path: validated GraphDelta applied to an expected base revision. System IR revisions are immutable values.

## Consequences
UI, AI builder, importers, and future tools must converge on the same change path. Wave 2 will define exact delta semantics.

## Falsification / Revisit Criteria
Revisit if a required operation cannot be represented transactionally as a delta without violating the single-authority rule.
