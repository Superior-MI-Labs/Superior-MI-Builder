# architecture-check

Use before architecture-significant code changes.

Ask in order:
1. Does this capability already exist?
2. Can the existing owner be evolved instead of adding another owner?
3. Does this create a second write path or hidden state authority?
4. Does this belong in System IR, derived Core IR, runtime state, evidence, or an immutable artifact?
5. Can it be expressed behind an existing contract/capability?
6. Are effects and state ownership explicit?
7. Does it preserve compiler/runtime dependency rules?
8. What simpler alternative exists?
9. What evidence would falsify this design?

If architecture changes, write/update an ADR before implementation is considered complete.
