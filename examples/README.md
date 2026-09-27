# Examples

Executable acceptance examples live in integration tests and use only public contracts.

- `crates/smi-cli/tests/wave4_execution.rs`: direct System IR -> CoreProgram -> runtime characterization.
- `crates/smi-cli/tests/wave5_construction.rs`: construction recipe -> GraphDelta -> SystemGraph -> verify/lower -> runtime.

Wave 5 covers three materially different construction paths: typed linear dataflow, repeated stateful module instances, and explicitly authorized external effects with replay.
