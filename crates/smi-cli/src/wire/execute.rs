use core::fmt;

use smi_compiler::{
    BuildRequest, BuilderError, CapabilityAvailability, CatalogQuery, ConstructionError,
    ExplicitEffectInstance, IndependentReplicas, LinearDataPipeline, PipelineStage,
};
use smi_ir::{CapabilityRef, EffectRef, GraphDelta, InstanceId, ModuleKey};

use crate::{AgentBuilder, AgentError, BuilderBundle, StateSeed, WorkspaceError};

use super::request::{
    BuilderCommand, BuilderRequestDocument, PipelineStageSpec, StateSeedSpec, WireCatalogKind,
    BUILDER_REQUEST_SCHEMA,
};
use super::response::{
    BuilderResponse, BuilderResponseDocument, WireCatalogEntry, WireDiagnostic,
    WireInstanceOutputs, WireStateCell, WireToolsmithReason, WireTraceEvent,
};

/// Executes one structured agent request against one validated transport bundle.
///
/// # Errors
/// Returns [`BuilderWireError`] for malformed request semantics, invalid workspace contents, or a
/// compiler/runtime operation that cannot be completed safely.
pub fn execute_request(
    bundle: &BuilderBundle,
    request: &BuilderRequestDocument,
) -> Result<BuilderResponseDocument, BuilderWireError> {
    validate_request_schema(request)?;

    let workspace = bundle.build_workspace()?;
    let agent = AgentBuilder::new(&workspace);
    let response = execute_command(bundle, &agent, &request.request)?;

    Ok(BuilderResponseDocument::new(response))
}

fn validate_request_schema(request: &BuilderRequestDocument) -> Result<(), BuilderWireError> {
    if request.schema_version == BUILDER_REQUEST_SCHEMA {
        return Ok(());
    }

    Err(BuilderWireError::UnsupportedRequestSchema {
        found: request.schema_version,
        supported: BUILDER_REQUEST_SCHEMA,
    })
}

fn execute_command(
    bundle: &BuilderBundle,
    agent: &AgentBuilder<'_>,
    command: &BuilderCommand,
) -> Result<BuilderResponse, BuilderWireError> {
    match command {
        BuilderCommand::Catalog {
            kind,
            prefix,
            limit,
        } => execute_catalog(agent, *kind, prefix.as_deref(), *limit),
        BuilderCommand::Capability { capability } => Ok(execute_capability(agent, capability)),
        BuilderCommand::ComposePipeline { scope, stages } => execute_pipeline(agent, scope, stages),
        BuilderCommand::ComposeReplicas {
            scope,
            module,
            count,
        } => execute_replicas(agent, scope, module, *count),
        BuilderCommand::ComposeEffect {
            instance,
            module,
            grants,
        } => execute_effect(agent, instance, module, grants),
        BuilderCommand::VerifyDelta { delta } => execute_verification(agent, delta),
        BuilderCommand::SimulateDelta { delta, state_seeds } => {
            execute_simulation(agent, delta, state_seeds)
        }
        BuilderCommand::ApplyVerifiedDelta { delta } => execute_apply(bundle, agent, delta),
    }
}

fn execute_catalog(
    agent: &AgentBuilder<'_>,
    kind: WireCatalogKind,
    prefix: Option<&str>,
    limit: usize,
) -> Result<BuilderResponse, BuilderWireError> {
    let query = CatalogQuery::new(kind.into(), prefix.map(str::to_owned), limit)?;
    let result = agent.query_catalog(&query);

    Ok(BuilderResponse::Catalog {
        entries: result
            .entries()
            .iter()
            .cloned()
            .map(WireCatalogEntry::from)
            .collect(),
        truncated: result.truncated(),
    })
}

fn execute_capability(agent: &AgentBuilder<'_>, capability: &CapabilityRef) -> BuilderResponse {
    match agent.capability_availability(capability) {
        CapabilityAvailability::Available {
            capability,
            providers,
        } => BuilderResponse::CapabilityAvailable {
            capability,
            providers,
        },
        CapabilityAvailability::ToolsmithRequired(request) => BuilderResponse::ToolsmithRequired {
            capability: request.capability().clone(),
            reason: WireToolsmithReason::from(request.reason()),
        },
    }
}

fn execute_pipeline(
    agent: &AgentBuilder<'_>,
    scope: &InstanceId,
    stages: &[PipelineStageSpec],
) -> Result<BuilderResponse, BuilderWireError> {
    let resolved = stages
        .iter()
        .map(|stage| PipelineStage::new(stage.label.clone(), stage.module.clone()))
        .collect();
    let recipe =
        LinearDataPipeline::new(scope.clone(), resolved).map_err(construction_wire_error)?;
    let delta = agent.propose(&BuildRequest::LinearDataPipeline(recipe))?;

    Ok(BuilderResponse::Proposal { delta })
}

fn execute_replicas(
    agent: &AgentBuilder<'_>,
    scope: &InstanceId,
    module: &ModuleKey,
    count: u16,
) -> Result<BuilderResponse, BuilderWireError> {
    let recipe = IndependentReplicas::new(scope.clone(), module.clone(), count)
        .map_err(construction_wire_error)?;
    let delta = agent.propose(&BuildRequest::IndependentReplicas(recipe))?;

    Ok(BuilderResponse::Proposal { delta })
}

fn execute_effect(
    agent: &AgentBuilder<'_>,
    instance: &InstanceId,
    module: &ModuleKey,
    grants: &[EffectRef],
) -> Result<BuilderResponse, BuilderWireError> {
    let recipe = ExplicitEffectInstance::new(instance.clone(), module.clone(), grants.to_vec())
        .map_err(construction_wire_error)?;
    let delta = agent.propose(&BuildRequest::ExplicitEffectInstance(recipe))?;

    Ok(BuilderResponse::Proposal { delta })
}

fn execute_verification(
    agent: &AgentBuilder<'_>,
    delta: &GraphDelta,
) -> Result<BuilderResponse, BuilderWireError> {
    let inspection = agent.inspect(delta)?;
    let revision = inspection
        .graph()
        .revision()
        .map_err(|error| BuilderWireError::Revision(error.to_string()))?;
    let diagnostics = inspection
        .verification()
        .diagnostics()
        .iter()
        .map(|diagnostic| WireDiagnostic::new(diagnostic.code(), diagnostic.to_string()))
        .collect();

    Ok(BuilderResponse::Verification {
        revision,
        valid: inspection.verification().is_valid(),
        diagnostics,
    })
}

fn execute_simulation(
    agent: &AgentBuilder<'_>,
    delta: &GraphDelta,
    state_seeds: &[StateSeedSpec],
) -> Result<BuilderResponse, BuilderWireError> {
    let seeds = state_seeds
        .iter()
        .cloned()
        .map(|seed| StateSeed::new(seed.instance, seed.slot, seed.value))
        .collect::<Vec<_>>();
    let simulation = agent.simulate(delta, &seeds)?;

    Ok(BuilderResponse::Simulation {
        revision: simulation.revision().clone(),
        outputs: simulation
            .execution()
            .outputs()
            .iter()
            .map(|output| WireInstanceOutputs {
                instance: output.instance().clone(),
                values: output.values().to_vec(),
            })
            .collect(),
        final_state: simulation
            .final_state()
            .cells()
            .map(|(key, value)| WireStateCell {
                instance: key.instance().clone(),
                slot: key.slot().clone(),
                value: value.clone(),
            })
            .collect(),
        trace: simulation
            .execution()
            .trace()
            .events()
            .iter()
            .map(WireTraceEvent::from)
            .collect(),
    })
}

fn execute_apply(
    bundle: &BuilderBundle,
    agent: &AgentBuilder<'_>,
    delta: &GraphDelta,
) -> Result<BuilderResponse, BuilderWireError> {
    let graph = agent.apply_verified(delta)?;
    let revision = graph
        .revision()
        .map_err(|error| BuilderWireError::Revision(error.to_string()))?;

    Ok(BuilderResponse::Applied {
        revision,
        bundle: Box::new(bundle.clone().with_graph(graph)),
    })
}

fn construction_wire_error(error: ConstructionError) -> BuilderWireError {
    BuilderWireError::Agent(AgentError::Builder(BuilderError::Construction(error)))
}

/// Failure in the structured builder transport/orchestration boundary.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum BuilderWireError {
    UnsupportedRequestSchema { found: u16, supported: u16 },
    Workspace(WorkspaceError),
    Revision(String),
    Agent(AgentError),
}

impl BuilderWireError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::UnsupportedRequestSchema { .. } => "B6100",
            Self::Workspace(_) => "B6000",
            Self::Revision(_) => "B6101",
            Self::Agent(error) => error.code(),
        }
    }
}

impl fmt::Display for BuilderWireError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedRequestSchema { found, supported } => write!(
                formatter,
                "unsupported builder request schema {found}; supported schema is {supported}"
            ),
            Self::Workspace(error) => error.fmt(formatter),
            Self::Revision(message) => {
                write!(formatter, "cannot identify candidate revision: {message}")
            }
            Self::Agent(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for BuilderWireError {}

impl From<WorkspaceError> for BuilderWireError {
    fn from(value: WorkspaceError) -> Self {
        Self::Workspace(value)
    }
}

impl From<AgentError> for BuilderWireError {
    fn from(value: AgentError) -> Self {
        Self::Agent(value)
    }
}

impl From<BuilderError> for BuilderWireError {
    fn from(value: BuilderError) -> Self {
        Self::Agent(AgentError::Builder(value))
    }
}
