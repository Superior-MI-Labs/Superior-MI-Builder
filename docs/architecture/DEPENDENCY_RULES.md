# Dependency Rules

```text
             smi-ir
            /      \
           v        v
smi-compiler      smi-runtime
           \        /
            \      /
             smi-cli
```

Read arrows as dependency-on: compiler/runtime depend on IR; CLI may depend on all. Compiler and runtime must not depend on each other. IR depends on no workspace crate.

The check is implemented in `scripts/check_architecture.py`.
