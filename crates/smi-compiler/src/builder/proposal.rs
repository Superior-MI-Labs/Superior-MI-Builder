use smi_ir::{DefinitionRegistry, GraphDelta, SystemGraph};

use crate::{
    verify_and_resolve, ExplicitEffectInstance, IndependentReplicas, LinearDataPipeline,
    VerificationReport,
};

use super::BuilderError;

/// Closed set of Wave 5 construction recipes exposed to AI agents in R1.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuildRequest {
    LinearDataPipeline(LinearDataPipeline),
    IndependentReplicas(IndependentReplicas),
    ExplicitEffectInstance(ExplicitEffectInstance),
}

/// Ephemeral candidate produced by applying a proposed delta to a graph clone.
///
/// The candidate is not a new structural authority. Persistence still requires the caller to retain
/// the resulting ordinary `SystemGraph` through the existing `GraphDelta` write path.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CandidateInspection {
    graph: SystemGraph,
    verification: VerificationReport,
}

impl CandidateInspection {
    #[must_use]
    pub const fn new(graph: SystemGraph, verification: VerificationReport) -> Self {
        Self {
            graph,
            verification,
        }
    }

    #[must_use]
    pub const fn graph(&self) -> &SystemGraph {
        &self.graph
    }

    #[must_use]
    pub const fn verification(&self) -> &VerificationReport {
        &self.verification
    }

    #[must_use]
    pub fn into_graph(self) -> SystemGraph {
        self.graph
    }
}

/// Expands one explicit R1 construction request to the ordinary `GraphDelta` protocol.
///
/// # Errors
/// Returns [`BuilderError`] when the selected construction recipe rejects its parameters or base
/// graph. No source code generation or alternate structural mutation path is available here.
pub fn propose_delta(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    request: &BuildRequest,
) -> Result<GraphDelta, BuilderError> {
    match request {
        BuildRequest::LinearDataPipeline(recipe) => recipe.expand(graph, registry),
        BuildRequest::IndependentReplicas(recipe) => recipe.expand(graph, registry),
        BuildRequest::ExplicitEffectInstance(recipe) => recipe.expand(graph, registry),
    }
    .map_err(BuilderError::from)
}

/// Applies a proposed `GraphDelta` to a clone and runs the canonical verifier/resolver on the result.
///
/// # Errors
/// Returns [`BuilderError`] if the delta itself cannot be applied to the exact base revision.
pub fn inspect_candidate(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    delta: &GraphDelta,
) -> Result<CandidateInspection, BuilderError> {
    let candidate = delta.apply(graph, registry)?;
    let verification = verify_and_resolve(&candidate, registry);
    Ok(CandidateInspection::new(candidate, verification))
}
