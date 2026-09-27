use core::fmt;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use smi_compiler::MemoryArtifactSource;
use smi_ir::{
    ArtifactRef, CapabilityDescriptor, ContractDescriptor, DefinitionRegistry, EffectDescriptor,
    GraphError, ModuleManifest, RegisterOutcome, RegistryError, StateDescriptor, SystemGraph,
};

pub const BUILDER_BUNDLE_SCHEMA: u16 = 1;

/// Raw immutable artifact bytes carried by the bounded R1 agent transport.
///
/// This is a transport convenience, not artifact identity. The declared [`ArtifactRef`] is checked
/// against the bytes before the workspace is accepted.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactPayload {
    reference: ArtifactRef,
    bytes: Vec<u8>,
}

impl ArtifactPayload {
    #[must_use]
    pub const fn new(reference: ArtifactRef, bytes: Vec<u8>) -> Self {
        Self { reference, bytes }
    }

    #[must_use]
    pub const fn reference(&self) -> &ArtifactRef {
        &self.reference
    }

    #[must_use]
    pub fn bytes(&self) -> &[u8] {
        &self.bytes
    }
}

/// Self-contained transport bundle for one bounded AI Builder interaction.
///
/// The bundle is not a second registry or graph authority. Loading reconstructs the ordinary
/// [`DefinitionRegistry`], validates artifact content identity, and validates the contained
/// [`SystemGraph`] against that registry.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BuilderBundle {
    schema_version: u16,
    contracts: Vec<ContractDescriptor>,
    capabilities: Vec<CapabilityDescriptor>,
    effects: Vec<EffectDescriptor>,
    states: Vec<StateDescriptor>,
    modules: Vec<ModuleManifest>,
    graph: SystemGraph,
    artifacts: Vec<ArtifactPayload>,
}

impl BuilderBundle {
    #[must_use]
    pub const fn new(
        contracts: Vec<ContractDescriptor>,
        capabilities: Vec<CapabilityDescriptor>,
        effects: Vec<EffectDescriptor>,
        states: Vec<StateDescriptor>,
        modules: Vec<ModuleManifest>,
        graph: SystemGraph,
        artifacts: Vec<ArtifactPayload>,
    ) -> Self {
        Self {
            schema_version: BUILDER_BUNDLE_SCHEMA,
            contracts,
            capabilities,
            effects,
            states,
            modules,
            graph,
            artifacts,
        }
    }

    #[must_use]
    pub const fn schema_version(&self) -> u16 {
        self.schema_version
    }

    #[must_use]
    pub const fn graph(&self) -> &SystemGraph {
        &self.graph
    }

    #[must_use]
    pub fn artifacts(&self) -> &[ArtifactPayload] {
        &self.artifacts
    }

    #[must_use]
    pub fn with_graph(mut self, graph: SystemGraph) -> Self {
        self.graph = graph;
        self
    }

    /// Reconstructs and validates the canonical in-memory authorities carried by this transport.
    ///
    /// # Errors
    /// Returns [`WorkspaceError`] for unsupported schema versions, duplicate transport entries,
    /// registry collisions, artifact identity mismatch, or an invalid base graph.
    pub fn build_workspace(&self) -> Result<BuilderWorkspace, WorkspaceError> {
        if self.schema_version != BUILDER_BUNDLE_SCHEMA {
            return Err(WorkspaceError::UnsupportedSchema {
                found: self.schema_version,
                supported: BUILDER_BUNDLE_SCHEMA,
            });
        }

        let mut registry = DefinitionRegistry::new();
        register_contracts(&mut registry, &self.contracts)?;
        register_capabilities(&mut registry, &self.capabilities)?;
        register_effects(&mut registry, &self.effects)?;
        register_states(&mut registry, &self.states)?;
        register_modules(&mut registry, &self.modules)?;

        self.graph
            .validate_against_registry(&registry)
            .map_err(WorkspaceError::InvalidGraph)?;

        let mut artifacts = MemoryArtifactSource::new();
        let mut seen_artifacts = BTreeSet::new();
        for payload in &self.artifacts {
            if !seen_artifacts.insert(payload.reference.clone()) {
                return Err(WorkspaceError::DuplicateArtifact {
                    artifact: payload.reference.clone(),
                });
            }
            let actual = artifacts.insert(payload.bytes.clone());
            if actual != payload.reference {
                return Err(WorkspaceError::ArtifactIdentityMismatch {
                    expected: payload.reference.clone(),
                    actual,
                });
            }
        }

        Ok(BuilderWorkspace::new(
            registry,
            self.graph.clone(),
            artifacts,
        ))
    }
}

/// Validated in-memory authorities reconstructed from a transport bundle.
#[derive(Clone, Debug)]
pub struct BuilderWorkspace {
    registry: DefinitionRegistry,
    graph: SystemGraph,
    artifacts: MemoryArtifactSource,
}

impl BuilderWorkspace {
    #[must_use]
    pub const fn new(
        registry: DefinitionRegistry,
        graph: SystemGraph,
        artifacts: MemoryArtifactSource,
    ) -> Self {
        Self {
            registry,
            graph,
            artifacts,
        }
    }

    #[must_use]
    pub const fn registry(&self) -> &DefinitionRegistry {
        &self.registry
    }

    #[must_use]
    pub const fn graph(&self) -> &SystemGraph {
        &self.graph
    }

    #[must_use]
    pub const fn artifacts(&self) -> &MemoryArtifactSource {
        &self.artifacts
    }
}

/// Invalid agent transport workspace.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum WorkspaceError {
    UnsupportedSchema {
        found: u16,
        supported: u16,
    },
    DuplicateDefinition {
        kind: &'static str,
        identity: String,
    },
    Registry(RegistryError),
    InvalidGraph(GraphError),
    DuplicateArtifact {
        artifact: ArtifactRef,
    },
    ArtifactIdentityMismatch {
        expected: ArtifactRef,
        actual: ArtifactRef,
    },
}

impl fmt::Display for WorkspaceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedSchema { found, supported } => write!(
                formatter,
                "unsupported builder bundle schema {found}; supported schema is {supported}"
            ),
            Self::DuplicateDefinition { kind, identity } => {
                write!(
                    formatter,
                    "duplicate {kind} definition '{identity}' in builder bundle"
                )
            }
            Self::Registry(error) => error.fmt(formatter),
            Self::InvalidGraph(error) => write!(formatter, "invalid bundle SystemGraph: {error}"),
            Self::DuplicateArtifact { artifact } => write!(
                formatter,
                "duplicate artifact payload '{}:{}'",
                artifact.sha256(),
                artifact.size_bytes()
            ),
            Self::ArtifactIdentityMismatch { expected, actual } => write!(
                formatter,
                "artifact payload identity mismatch: expected '{}:{}', actual '{}:{}'",
                expected.sha256(),
                expected.size_bytes(),
                actual.sha256(),
                actual.size_bytes()
            ),
        }
    }
}

impl std::error::Error for WorkspaceError {}

impl From<RegistryError> for WorkspaceError {
    fn from(value: RegistryError) -> Self {
        Self::Registry(value)
    }
}

fn register_contracts(
    registry: &mut DefinitionRegistry,
    descriptors: &[ContractDescriptor],
) -> Result<(), WorkspaceError> {
    for descriptor in descriptors {
        let identity = descriptor.reference().to_string();
        reject_duplicate(
            "contract",
            identity,
            registry.register_contract(descriptor.clone())?,
        )?;
    }
    Ok(())
}

fn register_capabilities(
    registry: &mut DefinitionRegistry,
    descriptors: &[CapabilityDescriptor],
) -> Result<(), WorkspaceError> {
    for descriptor in descriptors {
        let identity = descriptor.reference().to_string();
        reject_duplicate(
            "capability",
            identity,
            registry.register_capability(descriptor.clone())?,
        )?;
    }
    Ok(())
}

fn register_effects(
    registry: &mut DefinitionRegistry,
    descriptors: &[EffectDescriptor],
) -> Result<(), WorkspaceError> {
    for descriptor in descriptors {
        let identity = descriptor.reference().to_string();
        reject_duplicate(
            "effect",
            identity,
            registry.register_effect(descriptor.clone())?,
        )?;
    }
    Ok(())
}

fn register_states(
    registry: &mut DefinitionRegistry,
    descriptors: &[StateDescriptor],
) -> Result<(), WorkspaceError> {
    for descriptor in descriptors {
        let identity = descriptor.reference().to_string();
        reject_duplicate(
            "state",
            identity,
            registry.register_state(descriptor.clone())?,
        )?;
    }
    Ok(())
}

fn register_modules(
    registry: &mut DefinitionRegistry,
    manifests: &[ModuleManifest],
) -> Result<(), WorkspaceError> {
    for manifest in manifests {
        let identity = manifest.reference().to_string();
        reject_duplicate(
            "module",
            identity,
            registry.register_module(manifest.clone())?,
        )?;
    }
    Ok(())
}

fn reject_duplicate(
    kind: &'static str,
    identity: String,
    outcome: RegisterOutcome,
) -> Result<(), WorkspaceError> {
    match outcome {
        RegisterOutcome::Registered => Ok(()),
        RegisterOutcome::AlreadyRegistered => {
            Err(WorkspaceError::DuplicateDefinition { kind, identity })
        }
    }
}
