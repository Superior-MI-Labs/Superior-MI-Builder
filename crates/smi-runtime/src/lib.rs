#![doc = "Deterministic reference execution boundary for Superior MI Builder."]

mod runtime;

pub use runtime::{
    CancellationToken, EffectHost, EffectHostError, EffectRequest, ExecutionFailure,
    ExecutionResult, ExecutionTrace, InstanceOutputs, ReferenceRuntime, RejectEffects,
    ReplayEffectHost, RuntimeError, RuntimeState, StateCellKey, TraceEvent,
};

use smi_ir::SemanticVersion;

/// Compatibility smoke surface proving the runtime consumes IR without depending on compiler.
#[must_use]
pub fn describe_semantic_version(version: SemanticVersion) -> String {
    format!("runtime:semantic-v{version}")
}

#[cfg(test)]
mod tests {
    use super::describe_semantic_version;
    use smi_ir::SemanticVersion;

    #[test]
    fn runtime_sees_ir_without_compiler() {
        assert_eq!(
            describe_semantic_version(SemanticVersion::new(1, 0, 0)),
            "runtime:semantic-v1.0.0"
        );
    }
}
