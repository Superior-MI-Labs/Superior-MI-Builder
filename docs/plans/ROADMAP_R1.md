# Superior MI Builder R1 Roadmap

The roadmap is ordered. A wave begins only after the prior wave's acceptance gate is green.

## Wave 0 - Architecture & Agent Foundation
Repository authority, agent workflow, four-crate boundaries, CI, verification scaffolding.

## Wave 1 - Semantic Core
Types, identities, contracts, capabilities, effects, state-ownership descriptors, versioned serialization. Exit: golden and property tests establish deterministic semantic objects.

## Wave 2 - System IR & Composition
System graph, multi-artifact module manifests, unified immutable Definition Registry, content-addressed artifact references, manifest pinning, revision hashing, GraphDelta. Exit: deterministic composition and stale/invalid delta rejection.

## Wave 3 - Verifier & Resolver
Type/contract/effect/ownership/capability checks plus deterministic provider resolution and diagnostics. Add resource/lifecycle semantics only if a concrete typed environment model justifies them. Exit: negative corpus fails precisely and reproducibly.

## Wave 4 - Lowering & Reference Runtime
System IR -> Core IR, reference interpreter, state transitions, explicit effects, trace/replay, cancellation. Pattern expansion was deliberately deferred until a concrete recipe could define its semantics. Exit: pure, stateful, and effectful examples execute deterministically.

## Wave 5 - Construction Library
Concrete canonical patterns expand to ordinary GraphDelta and disappear before verification/lowering/runtime. Add a dialect only when an executable semantic gap requires it; roadmap labels are not quotas. Exit: multiple materially different programs use the same substrate without privileged paths.

## Wave 6 - AI Builder Surface
Bounded deterministic registry inspection, exact capability/toolsmith availability, qualified recipe composition, GraphDelta proposal/verification, side-effect-free reference simulation, verified apply, and versioned JSON agent transport. Exit: an external agent drives working construction without source editing and correctly reports missing semantic/provider capability closure instead of fabricating code.

## Wave 7 - Destructive Qualification & R1
Final planned Builder R1 wave. Fuzzing/property-style histories, fault injection, replay, architecture/authority audit, release-mode performance evidence, and the clean-room fresh-agent endpoint proof. Qualification may repair an owning earlier layer only when destructive evidence proves the endpoint cannot be represented honestly; such a repair must add a regression test and rerun the full Wave 7 gate. Exit: `./scripts/qualify-r1.sh` passes on the pinned toolchain and Builder R1 reaches its release checkpoint. There is no planned Wave 8; failed qualification stays in Wave 7.

## R1 proof target
A fresh agent must be able to compose a persistent event-processing program, add fallback logging and a bounded queue through GraphDelta, verify and execute it, then correctly refuse to fabricate an unavailable primitive and instead request toolsmith work.

## Deferred beyond R1
Node editor, AIR rewrite, Chatterbox importer, self-training, specialist foundry, learned resolver, autonomous driver replacement, OS replacement, and unbounded self-modification.
