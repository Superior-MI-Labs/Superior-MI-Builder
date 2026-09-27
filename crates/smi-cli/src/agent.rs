use core::fmt;
use std::collections::BTreeSet;

use smi_compiler::{
    capability_availability, compile_reference, inspect_candidate, propose_delta, query_catalog,
    BuildRequest, BuilderError, CandidateInspection, CapabilityAvailability, CatalogQuery,
    CatalogResult, CompilationError, Diagnostic,
};
use smi_ir::{FieldName, GraphDelta, GraphRevision, InstanceId, RuntimeValue, SystemGraph};
use smi_runtime::{
    CancellationToken, ExecutionFailure, ExecutionResult, ReferenceRuntime, RejectEffects,
    RuntimeError, RuntimeState,
};

use crate::BuilderWorkspace;

/// One explicit state initialization used by safe reference simulation.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StateSeed {
    instance: InstanceId,
    slot: FieldName,
    value: RuntimeValue,
}

impl StateSeed {
    #[must_use]
    pub const fn new(instance: InstanceId, slot: FieldName, value: RuntimeValue) -> Self {
        Self {
            instance,
            slot,
            value,
        }
    }

    #[must_use]
    pub const fn instance(&self) -> &InstanceId {
        &self.instance
    }

    #[must_use]
    pub const fn slot(&self) -> &FieldName {
        &self.slot
    }

    #[must_use]
    pub const fn value(&self) -> &RuntimeValue {
        &self.value
    }
}

/// Side-effect-free simulation result for one candidate graph.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SimulationResult {
    revision: GraphRevision,
    execution: ExecutionResult,
    final_state: RuntimeState,
}

impl SimulationResult {
    #[must_use]
    pub const fn new(
        revision: GraphRevision,
        execution: ExecutionResult,
        final_state: RuntimeState,
    ) -> Self {
        Self {
            revision,
            execution,
            final_state,
        }
    }

    #[must_use]
    pub const fn revision(&self) -> &GraphRevision {
        &self.revision
    }

    #[must_use]
    pub const fn execution(&self) -> &ExecutionResult {
        &self.execution
    }

    #[must_use]
    pub const fn final_state(&self) -> &RuntimeState {
        &self.final_state
    }
}

/// Bounded AI-facing orchestration over existing registry/compiler/runtime authorities.
///
/// This type owns no structural state. Every operation is derived from the validated workspace and
/// returns ordinary catalog data, `GraphDelta`, candidate `SystemGraph`, or execution evidence.
pub struct AgentBuilder<'a> {
    workspace: &'a BuilderWorkspace,
}

impl<'a> AgentBuilder<'a> {
    #[must_use]
    pub const fn new(workspace: &'a BuilderWorkspace) -> Self {
        Self { workspace }
    }

    #[must_use]
    pub fn query_catalog(&self, query: &CatalogQuery) -> CatalogResult {
        query_catalog(self.workspace.registry(), query)
    }

    #[must_use]
    pub fn capability_availability(
        &self,
        capability: &smi_ir::CapabilityRef,
    ) -> CapabilityAvailability {
        capability_availability(self.workspace.registry(), capability)
    }

    /// Expands one explicit construction request to the canonical `GraphDelta` protocol.
    ///
    /// # Errors
    /// Returns [`AgentError`] when the selected recipe cannot produce a valid proposal.
    pub fn propose(&self, request: &BuildRequest) -> Result<GraphDelta, AgentError> {
        propose_delta(self.workspace.graph(), self.workspace.registry(), request)
            .map_err(AgentError::Builder)
    }

    /// Applies a candidate to a clone and runs canonical verification/resolution.
    ///
    /// # Errors
    /// Returns [`AgentError`] when the delta cannot be applied to the exact base revision.
    pub fn inspect(&self, delta: &GraphDelta) -> Result<CandidateInspection, AgentError> {
        inspect_candidate(self.workspace.graph(), self.workspace.registry(), delta)
            .map_err(AgentError::Builder)
    }

    /// Returns a new verified `SystemGraph` without mutating the bundle's base graph.
    ///
    /// # Errors
    /// Returns [`AgentError::Verification`] when the structurally applicable candidate fails the
    /// canonical verifier/resolver.
    pub fn apply_verified(&self, delta: &GraphDelta) -> Result<SystemGraph, AgentError> {
        let inspection = self.inspect(delta)?;
        if !inspection.verification().is_valid() {
            return Err(AgentError::Verification(
                inspection.verification().diagnostics().to_vec(),
            ));
        }
        Ok(inspection.into_graph())
    }

    /// Compiles and executes a candidate with external effects rejected.
    ///
    /// The simulation cannot grant or invoke real external authority. Stateful programs may be
    /// initialized only through explicit typed [`StateSeed`] values.
    ///
    /// # Errors
    /// Returns [`AgentError`] for invalid candidates, compilation failures, duplicate/invalid state
    /// seeds, or reference-runtime failures (including attempted external effects).
    pub fn simulate(
        &self,
        delta: &GraphDelta,
        seeds: &[StateSeed],
    ) -> Result<SimulationResult, AgentError> {
        let candidate = self.apply_verified(delta)?;
        let program = compile_reference(
            &candidate,
            self.workspace.registry(),
            self.workspace.artifacts(),
        )
        .map_err(AgentError::Compilation)?;

        let revision = program.source_revision().clone();
        let mut unique_seeds = BTreeSet::new();
        let mut runtime = ReferenceRuntime::new();
        for seed in seeds {
            let key = (seed.instance.clone(), seed.slot.clone());
            if !unique_seeds.insert(key) {
                return Err(AgentError::DuplicateStateSeed {
                    instance: seed.instance.clone(),
                    slot: seed.slot.clone(),
                });
            }
            runtime
                .seed_state(&program, &seed.instance, &seed.slot, seed.value.clone())
                .map_err(AgentError::StateSeed)?;
        }

        let mut effects = RejectEffects;
        let execution = runtime
            .execute(&program, &mut effects, &CancellationToken::new())
            .map_err(AgentError::Execution)?;
        Ok(SimulationResult::new(
            revision,
            execution,
            runtime.snapshot(),
        ))
    }
}

/// Failure at the orchestration layer of the AI Builder surface.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AgentError {
    Builder(BuilderError),
    Verification(Vec<Diagnostic>),
    Compilation(CompilationError),
    DuplicateStateSeed {
        instance: InstanceId,
        slot: FieldName,
    },
    StateSeed(RuntimeError),
    Execution(ExecutionFailure),
}

impl AgentError {
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Builder(_) => "B6200",
            Self::Verification(_) => "B6300",
            Self::Compilation(_) => "B6400",
            Self::DuplicateStateSeed { .. } | Self::StateSeed(_) => "B6500",
            Self::Execution(_) => "B6600",
        }
    }
}

impl fmt::Display for AgentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Builder(error) => error.fmt(formatter),
            Self::Verification(diagnostics) => {
                formatter.write_str("candidate failed verification: ")?;
                for (index, diagnostic) in diagnostics.iter().enumerate() {
                    if index > 0 {
                        formatter.write_str("; ")?;
                    }
                    let code = diagnostic.code();
                    write!(formatter, "{code} {diagnostic}")?;
                }
                Ok(())
            }
            Self::Compilation(error) => error.fmt(formatter),
            Self::DuplicateStateSeed { instance, slot } => write!(
                formatter,
                "state seed '{instance}.{slot}' is specified more than once"
            ),
            Self::StateSeed(error) => write!(formatter, "invalid state seed: {error}"),
            Self::Execution(failure) => {
                let error = failure.error();
                write!(formatter, "simulation failed: {error}")
            }
        }
    }
}

impl std::error::Error for AgentError {}
