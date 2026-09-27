# Wave 2 Generation-Side Verification

This file records only checks available in the generation environment. It is not the Wave 2 acceptance result.

## Run here
- `python3 scripts/check_architecture.py`
- `python3 -m py_compile scripts/check_architecture.py`
- `bash -n` over repository shell scripts
- active-plan count inspection
- structural source review for duplicate authorities and forbidden workspace dependencies

## Not available here
Rust/Cargo are absent from the generation sandbox, so rustfmt, clippy, compilation, and Rust tests remain authoritative on the development machine.

## Required development-machine gate

```bash
cargo fmt --all
./scripts/verify.sh
```
