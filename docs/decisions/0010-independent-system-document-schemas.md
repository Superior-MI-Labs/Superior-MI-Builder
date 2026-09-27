# ADR 0010 - Independent System Document Schemas

## Status
Accepted in Wave 3.

## Context
Wave 2 used one system-wire schema number for module manifests, SystemGraphs, and GraphDeltas. Because `ModuleKey` hashes canonical manifest bytes, a graph-only schema bump would have changed unrelated module identities.

## Alternatives
1. Keep one global document schema and accept cross-document content-hash churn.
2. Hash only an inner object payload while keeping one transport schema.
3. Separate the generic wire-envelope version from an independent schema version for each document kind.

## Decision
Choose option 3.

The canonical envelope contains `envelope`, `kind`, `schema`, and `object`. The envelope version changes only when the generic envelope contract changes. Each document kind owns its own schema version.

## Consequences
- Graph and delta schemas can evolve without perturbing canonical module-manifest bytes or `ModuleKey` hashes.
- Canonical decoding can distinguish envelope compatibility from document-kind compatibility.
- Wave 3 changes the pre-R1 canonical envelope once, so Wave 2 generated documents/module keys must be regenerated from source definitions.

## Falsification / Revisit Criteria
Revisit if content identity later moves to a formally canonical object payload independent of transport bytes and evidence shows that boundary is simpler while preserving deterministic identity and migration semantics.
