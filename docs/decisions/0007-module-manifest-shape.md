# ADR 0007 - Module Manifest Shape

## Context
A single implementation artifact and an unnamed list of capability requirements looked simpler, but both fail realistic future consumers. Model-backed modules may require code, weights, tokenizer, and configuration as separate content-addressed artifacts. A module may also need the same capability more than once in distinct roles.

## Alternatives
1. One implementation artifact + unique unnamed capability references.
2. Generic string/object metadata bags.
3. Named artifact bindings + named capability requirement slots, while keeping data ports/effects/state typed.

## Decision
Choose 3.

A module manifest contains named immutable artifact bindings, typed input/output ports, unique provided capability references, named required-capability slots, declared effects, and named instance-local state slots backed by ownership claims.

Artifact-role semantics remain module/runtime specific rather than being hard-coded into universal System IR.

## Consequences
- Chatterbox-like or model-backed modules can pin independently reusable weights/tokenizers/configs without repackaging them into one opaque blob.
- Resolver bindings in Wave 3 have stable requirement-slot identity.
- The same capability can legitimately be required twice under different roles.
- Generic lifecycle/resource metadata is not introduced in this ADR; those concepts require concrete typed semantics before admission.

## Falsification / Revisit Criteria
Revisit if materially different module families cannot express their immutable dependencies and interfaces without repeated special cases or generic untyped escape hatches.
