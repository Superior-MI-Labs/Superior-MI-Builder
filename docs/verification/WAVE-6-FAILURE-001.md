# Wave 6 Failure 001 - Oversized Transport Dispatcher

## Reproduction
WolfCat machine gate, Rust/Cargo 1.98.1:

```text
cargo fmt --all
./scripts/verify.sh
...
error: this function has too many lines (145/100)
  --> crates/smi-cli/src/wire/execute.rs:21:1
```

Clippy failed before the workspace test suite ran.

## Root cause
`execute_request` owned too many unrelated transport responsibilities at once: schema validation, command dispatch, catalog mapping, construction recipe setup, verification mapping, simulation mapping, and verified apply response assembly.

The immediate lint and the design issue point to the same owner: the transport dispatcher had become a monolithic orchestration function.

A broader process defect allowed it to escape packaging: the producing environment ran architecture/static checks but could not run the same all-target Clippy gate used by WolfCat.

## Rejected fixes
1. `#[allow(clippy::too_many_lines)]`: rejected because it hides an accurate maintainability signal.
2. Raising the workspace lint threshold: rejected because it weakens qualification globally for one function.
3. Moving the body unchanged into another large helper: rejected because it satisfies syntax without reducing responsibility concentration.

## Fix
- `execute_request` now validates the request, reconstructs the workspace, creates `AgentBuilder`, delegates one command, and wraps the response.
- command routing is a small `execute_command` match;
- catalog, capability, pipeline, replicas, effect, verification, simulation, and apply each have bounded helpers;
- behavior and authority paths are unchanged.

## Regression proof
A new tested static preflight scans Rust functions before the compiler gate. Against the exact failing `execute.rs` captured in the evidence ZIP it reports:

```text
PRE-SUBMIT STATIC: FAIL
- crates/smi-cli/src/wire/execute.rs:21: function execute_request has about 125 substantive source lines; split before the authoritative Clippy gate
```

The refactored tree passes the static preflight.

The authoritative regression remains:

```bash
./scripts/pre-submit.sh
```

Wave 6 is not closed until that command, via `./scripts/verify.sh`, passes on the pinned Rust 1.98.1 toolchain.

## Process correction
This failure promoted release qualification into a repository contract. See `docs/agent-workflow/RELEASE_QUALIFICATION.md`.
