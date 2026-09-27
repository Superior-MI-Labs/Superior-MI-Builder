## What changed

Describe the smallest owning-layer change.

## Why

What executable requirement, defect, or evidence justifies the change?

## Authority impact

- [ ] No new structural authority
- [ ] No second `GraphDelta`/mutation path
- [ ] State ownership remains explicit
- [ ] Effect authority remains explicit
- [ ] Provider selection is not hidden/arbitrary

## Tests

- [ ] Regression test reproduces the original issue or requirement
- [ ] Edge/adversarial cases added
- [ ] `./scripts/verify.sh` passes
- [ ] `./scripts/qualify-r1.sh` rerun if the R1 contract is affected

## Schema / compatibility

List any canonical wire/schema/version changes, or state `none`.
