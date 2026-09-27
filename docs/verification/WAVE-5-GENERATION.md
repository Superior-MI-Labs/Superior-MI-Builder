# Wave 5 Generation-Side Verification

The generation environment does not provide Rust/Cargo, so it cannot claim the development-machine acceptance gate.

Checks performed before packaging:
- uploaded Wave 5 baseline ZIP SHA-256 matched the user-provided sidecar;
- every file in the baseline matched the collector's internal SHA-256 manifest;
- baseline embedded `verify.exit-code` was `0`;
- architecture/dependency checker passes after Wave 5 updates;
- Python and shell scripts parse successfully;
- exactly one active wave plan remains;
- no `.rej`/`.orig` patch debris is present;
- construction source was reviewed for Rust-2021-only syntax and public-contract ownership;
- deterministic/negative tests were added for construction expansion;
- end-to-end tests exercise construction through the existing GraphDelta/verifier/lowering/runtime path.

Required machine gate:

```bash
cargo fmt --all
./scripts/verify.sh
```

If that fails, use `./scripts/collect-failure-evidence.sh` and diagnose from the exact failing source rather than patching from snippets.
