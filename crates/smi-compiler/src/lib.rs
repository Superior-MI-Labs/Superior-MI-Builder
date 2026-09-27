#![doc = "Deterministic construction, verification, resolution, and lowering for Superior MI Builder."]

mod builder;
mod construction;
mod diagnostics;
mod lowering;
mod resolution;
mod verify;

pub use builder::{
    capability_availability, inspect_candidate, propose_delta, query_catalog, BuildRequest,
    BuilderError, CandidateInspection, CapabilityAvailability, CatalogEntry, CatalogKind,
    CatalogQuery, CatalogResult, ToolsmithReason, ToolsmithRequest, MAX_CATALOG_RESULTS,
};
pub use construction::{
    ConstructionError, ExplicitEffectInstance, IndependentReplicas, LinearDataPipeline,
    PipelineStage,
};
pub use diagnostics::{ContractOwner, Diagnostic};
pub use lowering::{
    compile_reference, lower_reference, ArtifactSource, ArtifactSourceError, CompilationError,
    LoweringError, MemoryArtifactSource,
};
pub use resolution::{CapabilityResolution, ResolutionSource, ResolvedCapabilityBinding};
pub use verify::{verify_and_resolve, VerificationReport};

use smi_ir::SemanticVersion;

/// Compatibility smoke surface proving the compiler consumes IR without depending on runtime.
#[must_use]
pub fn describe_semantic_version(version: SemanticVersion) -> String {
    format!("compile:semantic-v{version}")
}

#[cfg(test)]
mod tests {
    use super::describe_semantic_version;
    use smi_ir::SemanticVersion;

    #[test]
    fn compiler_still_obeys_the_ir_only_dependency_boundary() {
        assert_eq!(
            describe_semantic_version(SemanticVersion::new(1, 0, 0)),
            "compile:semantic-v1.0.0"
        );
    }
}
