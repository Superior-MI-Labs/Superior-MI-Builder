# Release Qualification for AI-Agent Changes

## Why this exists
Waves 2 through 6 showed a consistent failure class: architectural checks passed, but the first Rust machine gate found mechanical compiler/Clippy defects. The defects were different, but the process failure was the same: the producing environment performed weaker checks than the consuming development machine.

Observed examples:
- documentation/closure/`must_use` Clippy lints;
- Rust-2024 syntax accidentally emitted into an edition-2021 workspace;
- a missing formatting trait exposed only by type checking;
- an unnecessary by-value test helper exposed by all-target Clippy;
- an oversized orchestration function exposed by `too_many_lines`.

The lesson is not to add one regex per historical bug. The lesson is to make release qualification symmetric with the real build gate, while keeping cheap static checks as an earlier filter.

## Artifact states
### DRAFT
Architecture or implementation is still changing. No release claim.

### CANDIDATE
The exact source tree is known, repository/static preflight passes, and tests have been designed, but the authoritative Rust toolchain has not completed the full gate on these bytes.

### QUALIFIED
The exact pinned Rust toolchain ran `./scripts/pre-submit.sh` successfully on the exact candidate bytes. Only this state may be described as release-ready/final for the wave.

## Canonical ladder
Run in this order. Stop on the first failure and fix from exact evidence.

1. **Provenance**
   - start from the exact verified base;
   - no `.rej` / `.orig` debris;
   - do not patch against reconstructed chat snippets.
2. **Static preflight tests**
   - `python3 -m unittest discover -s scripts/tests -p 'test_*.py'`
   - proves the checker itself still detects historical source-shape failures.
3. **Static repository preflight**
   - `python3 scripts/pre_submit_static.py`
   - checks exact toolchain pinning, edition-gated syntax, function-size headroom, unapproved Clippy suppression, patch debris, and selected historical lint shapes.
4. **Architecture gate**
   - `python3 scripts/check_architecture.py`
5. **Toolchain parity**
   - `rustc --version` must match `rust-toolchain.toml` exactly.
6. **Manifest/type preparation**
   - `cargo metadata --no-deps --format-version 1`
   - `cargo fmt --all --check`
   - `cargo check --workspace --all-targets`
7. **Lint gate**
   - `cargo clippy --workspace --all-targets -- -D warnings`
8. **Behavior gate**
   - `cargo test --workspace --all-targets`
9. **Documentation gate**
   - `RUSTDOCFLAGS='-D warnings' cargo doc --workspace --no-deps`
10. **Repository hygiene**
    - `git diff --check` when Git is available.
11. **Package integrity**
    - a non-Rust environment may package a clearly labeled **CANDIDATE** for qualification on the pinned machine;
    - a release/final archive may be created only after the exact tree is **QUALIFIED**;
    - when Rust is available, run `cargo fmt --all --check` before any candidate archive leaves the producing environment;
    - every `scripts/*.sh` entrypoint must be executable in the source tree and must remain executable after archive extraction;
    - inspect archive mode metadata and perform a fresh-extraction permission audit before handoff;
    - hash the archive and never modify qualified archive contents after the gate.

`scripts/pre-submit.sh` implements steps 2 through 10.

## AI-agent behavior
An agent that cannot run the Rust toolchain must still run the static preflight, but it must label the artifact **CANDIDATE**. It must not convert missing execution into confidence language such as “should pass,” “final static audit means complete,” or “functionally frozen.”

When an exact compiler is unavailable, the agent should spend its remaining review budget on:
- API ownership and call-site inspection, including whether helper parameters are actually consumed or should be borrowed;
- source-size/complexity scan;
- edition compatibility;
- exact changed-file review;
- negative/falsification test design;
- package provenance and hashes.

These reduce failure probability; they do not replace compilation.

## Function-size rule
Clippy's `too_many_lines` is a late signal for orchestration code. The static preflight uses a stricter heuristic (~90 substantive lines) as headroom. A large dispatcher should normally become:
- one schema/entry validator;
- one small command dispatcher;
- one helper per command/semantic responsibility.

Do not silence `too_many_lines` merely to qualify a release.

## Toolchain rule
Release qualification is reproducible only with an exact compiler/lint version. `rust-toolchain.toml` is therefore pinned. A toolchain bump is an explicit repository change and requires the complete gate again.
