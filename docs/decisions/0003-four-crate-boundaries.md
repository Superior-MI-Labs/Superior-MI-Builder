# ADR 0003: Four-Crate Initial Workspace

## Context
Too many crates prematurely encode uncertain subsystem boundaries; too few invite coupling.

## Alternatives
1. One crate.
2. Many domain crates from day one.
3. Four coarse crates: IR, compiler, runtime, CLI.

## Decision
Start with `smi-ir`, `smi-compiler`, `smi-runtime`, and `smi-cli`.

## Consequences
Compiler and runtime both depend on IR but not each other. CLI may integrate all three. New crates require evidence of lifecycle, dependency, testing, or ownership boundaries that justify them.

## Falsification / Revisit Criteria
Split a crate only when its internal responsibilities show sustained independent lifecycle or dependency pressure. Merge if a boundary proves artificial.
