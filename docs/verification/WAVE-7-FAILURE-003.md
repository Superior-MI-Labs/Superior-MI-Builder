# Wave 7 Qualification Failure 003 - Borrow-Only Request Passed By Value

## Failure
The third Wave 7 qualification candidate passed bootstrap, static preflight, architecture validation, formatting, and all-target compilation, then Clippy rejected `wave7_r1_proof.rs` because the `wire_request` test helper accepted `BuilderRequestDocument` by value even though the helper only borrowed it.

## Root cause
The helper's ownership signature did not match its behavior. `BuilderRequestDocument` is an immutable transport input in this path: the helper serializes it by reference, decodes a separate document, and forwards that decoded document to the canonical request executor. Claiming ownership of the original request added no semantic value and violated the project's `-D warnings` Clippy contract.

This is test-helper hygiene, not an architecture, runtime, or protocol defect.

## Correction
- change `wire_request` to accept `&BuilderRequestDocument`;
- pass request temporaries by reference at all Wave 7 call sites;
- preserve the serialization/decode round trip so the clean-room proof still exercises the external wire contract;
- add a static preflight regression that rejects borrow-only `BuilderRequestDocument` helper inputs passed by value;
- audit every new Wave 7 helper parameter for real ownership consumption.

## Regression proof
A corrected candidate is acceptable only when:
1. `wire_request` accepts `&BuilderRequestDocument`;
2. no Wave 7 helper accepts `BuilderRequestDocument` by value unless it genuinely consumes it;
3. the pre-submit static checker has a regression test for this ownership rule;
4. the full pinned Clippy `--workspace --all-targets -- -D warnings` gate passes on WolfCat; and
5. the clean-room R1 proof still crosses the JSON encode/decode boundary before calling `execute_request`.
