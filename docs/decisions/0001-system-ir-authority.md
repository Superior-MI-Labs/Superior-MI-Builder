# ADR 0001: System IR is the Canonical Structural Definition

## Context
The system will have source projections, UI projections, execution plans, runtime state, generated artifacts, and potentially filesystem representations. Multiple structural authorities would create reconciliation ambiguity.

## Alternatives
1. Filesystem as authority.
2. Runtime graph as authority.
3. System IR as authority with all other structural representations derived.

## Decision
Use System IR as the sole canonical structural definition. Core IR, execution plans, code projections, UI graphs, and filesystem layouts are derived.

## Consequences
Structural changes require a controlled System IR change path. Derived artifacts may be regenerated. Runtime mutable state remains owned separately and is not forced into System IR.

## Falsification / Revisit Criteria
Revisit only if an identified class of required structural state cannot be represented without making System IR operationally mutable or duplicating another authority.
