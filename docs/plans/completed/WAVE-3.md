# Wave 3 - Verifier & Resolver

## Objective
Turn structurally valid System IR into a deterministic, semantically verified graph plus an explicit capability-provider resolution. Reject ambiguity rather than hiding policy inside the resolver.

## Architecture decisions
- Verification and provider resolution live in `smi-compiler`; `smi-ir` remains structural/semantic vocabulary only.
- Capability provider inference is allowed only when exactly one active graph instance provides the exact required `CapabilityRef`.
- Multiple compatible providers are not ranked or guessed. The SystemGraph must explicitly bind the consumer's named requirement slot to one provider instance.
- Explicit capability bindings are structural composition and therefore live in SystemGraph/GraphDelta, not in resolver-local mutable state.
- R1 route type compatibility is exact `ValueType` equality. Subtyping/coercion is not invented implicitly.
- Declared effects are required authorities for R1 deployment verification: every declared effect must resolve to an effect definition/contract and be explicitly granted to the instance.
- State definitions referenced by active state slots must exist. Actual cells remain instance-local by `(InstanceId, slot)` so single-writer ownership is guaranteed by construction.
- Direct dataflow cycles and capability-dependency cycles are illegal in R1 until iteration/recursion semantics are explicit in later dialect/runtime work.
- Resource and lifecycle policy remains deferred; Wave 3 does not introduce untyped metadata or arbitrary provider scoring.

## Structural extension discovered by resolver design
Wave 3 adds `CapabilityBinding { consumer, slot, provider }` to SystemGraph plus GraphDelta bind/unbind operations. This is required to make multiple-provider situations explicit without creating hidden resolver policy.

The binding intentionally does not duplicate `CapabilityRef`; the required capability is derived from the consumer manifest's named requirement slot.

## Wire correction
Wave 3 separates the generic system-wire envelope version from each document kind's schema version. Module-manifest canonical bytes and content hashes must not change merely because SystemGraph or GraphDelta later evolve their own schemas.

## Verification passes
1. Structural graph/registry validation precondition.
2. Exact route type compatibility.
3. Active capability/effect/state definition existence.
4. Referenced capability/effect contract existence.
5. Effect-grant completeness.
6. Capability provider resolution using explicit binding or unique-provider inference only.
7. Dataflow cycle detection.
8. Capability-dependency cycle detection.
9. Mixed dataflow/capability dependency cycle detection.
10. Graph revision capture into the derived resolution only when no diagnostics remain.

## Diagnostic contract
Diagnostics are structured enum variants with stable short codes. Tests assert variants and identities rather than parsing prose.

## Acceptance gate
1. Unique compatible provider resolves deterministically without policy choice.
2. Multiple providers produce a stable ambiguity diagnostic until SystemGraph explicitly binds one.
3. An explicit binding to a non-provider is rejected semantically.
4. Missing provider, capability definition, contract, effect definition/grant, and state definition are diagnosed precisely.
5. Route type mismatch is rejected with source and destination types.
6. Dataflow, capability, and mixed dependency cycles are rejected deterministically.
7. Capability bindings are canonical, revision-bearing SystemGraph structure and mutate only through GraphDelta.
8. Document-kind wire schemas are independent so graph evolution cannot invalidate unrelated module-manifest hashes.
9. `./scripts/verify.sh` passes on the Rust-enabled development machine.

## Non-scope
- Resource scoring or hardware placement
- Learned/provider ranking
- Automatic module instantiation from the registry
- Pattern expansion
- Core IR
- Runtime execution
- Optional effect semantics
- Type coercion/subtyping

## Handoff
Wave 4 consumes only a diagnostic-free graph plus its derived `CapabilityResolution`. It must not redo provider selection, invent a second capability-binding store, or bypass SystemGraph authority.
