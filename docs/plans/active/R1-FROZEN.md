# Active Plan: Builder R1 Frozen Checkpoint

Superior MI Builder R1 is qualified and frozen at the annotated `builder-r1` tag.

This file exists so fresh agents have exactly one active repository-status plan after R1 completion. It is not a Wave 8.

## Current objective

Preserve Builder R1 as a stable substrate. New product/program work should consume the R1 contracts from a separate program or explicit post-R1 branch.

## Change rule

Do not modify Builder merely because a higher-level system needs a feature. First determine whether the requirement can live above Builder using existing typed capabilities, modules, `GraphDelta`, lowering, runtime and effect boundaries.

A Builder change requires:

1. a concrete executable deficiency;
2. identification of the owning layer;
3. at least two considered approaches;
4. regression and adversarial tests;
5. explicit schema/authority analysis;
6. requalification if the R1 contract is affected.

## Next exploration

See `docs/next/MODEL_EXECUTION_FABRIC_R0.md` for the current post-R1 model/runtime integration concept.
