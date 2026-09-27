# ADR 0009 - Explicit Capability Binding for Ambiguous Providers

## Status
Accepted in Wave 3.

## Context
A consumer requirement slot can have zero, one, or many active compatible providers. Choosing an arbitrary provider by lexical order would be reproducible but semantically unjustified hidden policy. The resolver also cannot own a mutable private binding table without becoming a second composition authority.

## Alternatives
1. Lexicographically select the first compatible provider.
2. Add a generic scoring/ranking policy now.
3. Store resolver-local provider assignments outside SystemGraph.
4. Infer only when exactly one provider exists; otherwise require an explicit SystemGraph binding.

## Decision
Choose option 4.

`CapabilityBinding` names consumer instance, requirement slot, and provider instance. The capability identity is derived from the consumer manifest requirement and is not duplicated in the binding.

## Consequences
- Unique-provider cases remain automatic.
- Ambiguity is visible and actionable.
- SystemGraph remains the composition authority.
- Repeated slots requiring the same capability can bind different providers.
- Future learned/resource-aware selection can propose GraphDelta bindings without silently changing resolver semantics.

## Falsification / Revisit Criteria
Revisit only if a concrete use case requires provider choice that cannot be expressed as explicit composition or a future typed deployment policy, and that policy can remain derived without becoming another structural authority.
