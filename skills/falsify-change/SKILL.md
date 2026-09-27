# falsify-change

Review changes adversarially without inventing cosmetic criticism.

Try to break claims through:
- duplicate authority/write paths
- stale revision races
- incompatible types/contracts
- hidden effects
- undeclared state
- lifecycle leaks
- dependency inversion
- nondeterminism
- malformed/hostile input
- partial failure/cancellation
- resource exhaustion
- replay disagreement

Prioritize failures that would invalidate an architectural claim. Do not demand complexity merely to make the review longer.

For bug fixes, first reproduce the exact failure and identify the canonical owner of the violated invariant. Add a regression test plus at least one adversarial edge/negative case that could disprove the diagnosis. Reject fixes that only silence diagnostics, loosen gates, change toolchain/edition without architectural justification, or duplicate an existing authority. If source context is incomplete or a patch rejects, stop and collect exact-state evidence before editing further.
