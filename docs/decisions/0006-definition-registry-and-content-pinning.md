# ADR 0006 - Unified Definition Registry and Content Pinning

## Context
Wave 3 needs canonical lookup for contracts, capabilities, effects, states, and module implementations. A module-only registry would force a second semantic registry later. Semantic version labels alone also cannot prove that a referenced module version still has the same content.

## Alternatives
1. Separate semantic and module registries.
2. Embed semantic definitions into every module manifest.
3. One immutable Definition Registry plus content-pinned module keys.

## Decision
Choose 3.

`DefinitionRegistry` is the one immutable catalog for semantic definitions and module manifests. `SystemGraph` remains the separate composition authority.

A `ModuleKey` combines semantic module identity/version with SHA-256 of the canonical manifest. Artifacts are likewise content-addressed by SHA-256.

## Consequences
- Wave 3 gets one definition lookup authority.
- Registry corruption/version reuse is detectable by graph pins.
- Graphs remain independent of file paths and artifact locations.
- Registry registration is append-only by semantic version: exact duplicates are idempotent, conflicting content is rejected.

## Falsification / Revisit Criteria
Revisit only if one registry cannot serve immutable definition lookup without acquiring provider-selection, composition, or runtime-state responsibilities. If those responsibilities appear, split the responsibility rather than duplicating definition truth.
