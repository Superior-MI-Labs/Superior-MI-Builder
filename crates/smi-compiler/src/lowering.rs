use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

use smi_ir::{
    ArtifactRef, CoreEffectResult, CoreInputBinding, CoreInstance, CoreModule, CoreOperation,
    CoreProgram, CoreStateSlot, CoreValueId, DefinitionRegistry, EffectRef, FieldName,
    GraphRevision, InstanceId, ModuleManifest, Sha256Digest, SystemGraph, ValueType,
};

use crate::diagnostics::Diagnostic;
use crate::resolution::CapabilityResolution;
use crate::verify::verify_and_resolve;

const REFERENCE_CORE_ARTIFACT: &str = "reference_core";

/// Error returned by an immutable artifact source.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ArtifactSourceError {
    NotFound,
    Other(String),
}

impl fmt::Display for ArtifactSourceError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => formatter.write_str("artifact was not found"),
            Self::Other(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for ArtifactSourceError {}

/// Read-only source of immutable artifact bytes keyed by content identity.
pub trait ArtifactSource {
    /// Loads the exact bytes for an artifact reference.
    ///
    /// # Errors
    /// Returns [`ArtifactSourceError`] when the bytes are unavailable.
    fn load(&self, artifact: &ArtifactRef) -> Result<Vec<u8>, ArtifactSourceError>;
}

/// Small deterministic artifact source useful for reference execution and tests.
#[derive(Clone, Debug, Default)]
pub struct MemoryArtifactSource {
    artifacts: BTreeMap<Sha256Digest, Vec<u8>>,
}

impl MemoryArtifactSource {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            artifacts: BTreeMap::new(),
        }
    }

    /// Stores bytes and returns their exact immutable artifact reference.
    #[must_use]
    pub fn insert(&mut self, bytes: Vec<u8>) -> ArtifactRef {
        let digest = Sha256Digest::of_bytes(&bytes);
        let reference = ArtifactRef::new(digest.clone(), bytes.len() as u64);
        self.artifacts.insert(digest, bytes);
        reference
    }
}

impl ArtifactSource for MemoryArtifactSource {
    fn load(&self, artifact: &ArtifactRef) -> Result<Vec<u8>, ArtifactSourceError> {
        self.artifacts
            .get(artifact.sha256())
            .cloned()
            .ok_or(ArtifactSourceError::NotFound)
    }
}

/// Failure while converting verified System IR into the reference Core execution artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LoweringError {
    GraphRevisionUnavailable {
        message: String,
    },
    MissingReferenceCoreArtifact {
        instance: InstanceId,
    },
    ArtifactUnavailable {
        instance: InstanceId,
        message: String,
    },
    ArtifactSizeMismatch {
        instance: InstanceId,
    },
    ArtifactDigestMismatch {
        instance: InstanceId,
    },
    InvalidCoreArtifact {
        instance: InstanceId,
        message: String,
    },
    InterfaceMismatch {
        instance: InstanceId,
        message: String,
    },
    UnboundInput {
        instance: InstanceId,
        input: FieldName,
    },
    UnknownStateSlot {
        instance: InstanceId,
        slot: FieldName,
    },
    StateTypeMismatch {
        instance: InstanceId,
        slot: FieldName,
    },
    UndeclaredEffect {
        instance: InstanceId,
        effect: EffectRef,
    },
    EffectContractMismatch {
        instance: InstanceId,
        effect: EffectRef,
        message: String,
    },
    UnsupportedReferenceType {
        instance: InstanceId,
        context: String,
    },
    UnsupportedCapabilityRequirement {
        instance: InstanceId,
        slot: FieldName,
    },
    DataflowCycle,
    InvalidDerivedProgram {
        message: String,
    },
}

impl fmt::Display for LoweringError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::GraphRevisionUnavailable { message } => {
                write!(formatter, "graph revision unavailable: {message}")
            }
            Self::MissingReferenceCoreArtifact { instance } => write!(
                formatter,
                "instance '{instance}' has no '{REFERENCE_CORE_ARTIFACT}' artifact"
            ),
            Self::ArtifactUnavailable { instance, message } => {
                write!(
                    formatter,
                    "cannot load Core artifact for '{instance}': {message}"
                )
            }
            Self::ArtifactSizeMismatch { instance } => {
                write!(formatter, "Core artifact size mismatch for '{instance}'")
            }
            Self::ArtifactDigestMismatch { instance } => {
                write!(formatter, "Core artifact digest mismatch for '{instance}'")
            }
            Self::InvalidCoreArtifact { instance, message } => {
                write!(
                    formatter,
                    "invalid Core artifact for '{instance}': {message}"
                )
            }
            Self::InterfaceMismatch { instance, message } => {
                write!(
                    formatter,
                    "Core interface mismatch for '{instance}': {message}"
                )
            }
            Self::UnboundInput { instance, input } => {
                write!(
                    formatter,
                    "Core input '{instance}.{input}' is not bound by a route"
                )
            }
            Self::UnknownStateSlot { instance, slot } => {
                write!(
                    formatter,
                    "Core artifact for '{instance}' references unknown state slot '{slot}'"
                )
            }
            Self::StateTypeMismatch { instance, slot } => {
                write!(
                    formatter,
                    "Core state type mismatch for '{instance}.{slot}'"
                )
            }
            Self::UndeclaredEffect { instance, effect } => write!(
                formatter,
                "Core artifact for '{instance}' invokes undeclared effect '{effect}'"
            ),
            Self::EffectContractMismatch {
                instance,
                effect,
                message,
            } => write!(
                formatter,
                "Core effect contract mismatch for '{instance}' effect '{effect}': {message}"
            ),
            Self::UnsupportedReferenceType { instance, context } => write!(
                formatter,
                "reference runtime cannot execute type used by '{instance}' in {context}"
            ),
            Self::UnsupportedCapabilityRequirement { instance, slot } => write!(
                formatter,
                "reference runtime cannot yet execute capability requirement '{instance}.{slot}'"
            ),
            Self::DataflowCycle => {
                formatter.write_str("cannot topologically lower a dataflow cycle")
            }
            Self::InvalidDerivedProgram { message } => {
                write!(formatter, "derived Core program is invalid: {message}")
            }
        }
    }
}

impl std::error::Error for LoweringError {}

/// Complete compilation failure. Verification errors remain distinct from lowering errors.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CompilationError {
    Verification(Vec<Diagnostic>),
    InvalidVerificationReport { message: String },
    Lowering(LoweringError),
}

impl fmt::Display for CompilationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Verification(diagnostics) => {
                write!(
                    formatter,
                    "System IR verification failed with {} diagnostic(s)",
                    diagnostics.len()
                )
            }
            Self::InvalidVerificationReport { message } => {
                write!(formatter, "verification report invariant failed: {message}")
            }
            Self::Lowering(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for CompilationError {}

/// Verifies System IR and lowers it to the deterministic R1 reference Core program.
///
/// Provider resolution is consumed only as verification evidence in Wave 4. Capability calls are
/// not invented until an executable use case requires them.
///
/// # Errors
/// Returns [`CompilationError`] when verification fails, immutable implementation artifacts cannot
/// be resolved exactly, or a module implementation disagrees with its manifest/contracts.
pub fn compile_reference(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    artifacts: &impl ArtifactSource,
) -> Result<CoreProgram, CompilationError> {
    let report = verify_and_resolve(graph, registry);
    if !report.is_valid() {
        return Err(CompilationError::Verification(
            report.diagnostics().to_vec(),
        ));
    }
    let resolution =
        report
            .resolution()
            .ok_or_else(|| CompilationError::InvalidVerificationReport {
                message: "valid verification report omitted capability resolution".to_owned(),
            })?;
    lower_reference(graph, registry, resolution, artifacts).map_err(CompilationError::Lowering)
}

/// Lowers an already verified graph using its exact derived capability resolution.
///
/// This function does not choose providers. It accepts Wave 3's resolution as evidence and rejects
/// it if it is not bound to the current graph revision.
///
/// # Errors
/// Returns [`LoweringError`] when the resolution is stale or reference implementation lowering fails.
pub fn lower_reference(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    resolution: &CapabilityResolution,
    artifacts: &impl ArtifactSource,
) -> Result<CoreProgram, LoweringError> {
    let revision = graph
        .revision()
        .map_err(|error| LoweringError::GraphRevisionUnavailable {
            message: error.to_string(),
        })?;
    if resolution.graph_revision() != &revision {
        return Err(LoweringError::GraphRevisionUnavailable {
            message: "capability resolution is not bound to the current graph revision".to_owned(),
        });
    }
    lower_verified(graph, registry, artifacts, revision)
}

fn lower_verified(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    artifacts: &impl ArtifactSource,
    revision: GraphRevision,
) -> Result<CoreProgram, LoweringError> {
    let order = topological_dataflow_order(graph)?;
    let route_sources = route_source_index(graph);
    let artifact_name = FieldName::new(REFERENCE_CORE_ARTIFACT).map_err(|error| {
        LoweringError::InvalidDerivedProgram {
            message: format!("invalid reference artifact field name: {error}"),
        }
    })?;
    let mut lowered_instances = Vec::with_capacity(order.len());
    for instance_id in order {
        lowered_instances.push(lower_instance(
            graph,
            registry,
            artifacts,
            &route_sources,
            &artifact_name,
            instance_id,
        )?);
    }
    let program = CoreProgram::new(revision, lowered_instances);
    program
        .validate()
        .map_err(|error| LoweringError::InvalidDerivedProgram {
            message: error.to_string(),
        })?;
    Ok(program)
}

fn lower_instance(
    graph: &SystemGraph,
    registry: &DefinitionRegistry,
    artifacts: &impl ArtifactSource,
    route_sources: &BTreeMap<(InstanceId, FieldName), (InstanceId, FieldName)>,
    artifact_name: &FieldName,
    instance_id: InstanceId,
) -> Result<CoreInstance, LoweringError> {
    let instance =
        graph
            .instance(&instance_id)
            .ok_or_else(|| LoweringError::InvalidDerivedProgram {
                message: format!("topological order referenced missing instance '{instance_id}'"),
            })?;
    let manifest = registry.resolve_module(instance.module()).ok_or_else(|| {
        LoweringError::InvalidDerivedProgram {
            message: format!(
                "verified module '{}' is missing from registry",
                instance.module()
            ),
        }
    })?;
    if let Some(requirement) = manifest.requires().first() {
        return Err(LoweringError::UnsupportedCapabilityRequirement {
            instance: instance_id,
            slot: requirement.slot().clone(),
        });
    }
    let binding = manifest.artifact(artifact_name).ok_or_else(|| {
        LoweringError::MissingReferenceCoreArtifact {
            instance: instance_id.clone(),
        }
    })?;
    let bytes = load_core_artifact(artifacts, &instance_id, binding.artifact())?;
    let core = CoreModule::from_canonical_bytes(&bytes).map_err(|error| {
        LoweringError::InvalidCoreArtifact {
            instance: instance_id.clone(),
            message: error.to_string(),
        }
    })?;
    validate_reference_module(&instance_id, &core, manifest, registry)?;
    let input_bindings = lower_input_bindings(&instance_id, manifest, route_sources)?;
    let state_slots = lower_state_slots(&instance_id, manifest, registry)?;
    let mut granted_effects = graph
        .effect_grants()
        .iter()
        .filter(|grant| grant.instance() == &instance_id)
        .map(|grant| grant.effect().clone())
        .collect::<Vec<_>>();
    granted_effects.sort();
    Ok(CoreInstance::new(
        instance_id,
        instance.module().clone(),
        binding.artifact().clone(),
        core,
        input_bindings,
        state_slots,
        granted_effects,
    ))
}

fn load_core_artifact(
    artifacts: &impl ArtifactSource,
    instance: &InstanceId,
    artifact: &ArtifactRef,
) -> Result<Vec<u8>, LoweringError> {
    let bytes = artifacts
        .load(artifact)
        .map_err(|error| LoweringError::ArtifactUnavailable {
            instance: instance.clone(),
            message: error.to_string(),
        })?;
    if bytes.len() as u64 != artifact.size_bytes() {
        return Err(LoweringError::ArtifactSizeMismatch {
            instance: instance.clone(),
        });
    }
    if &Sha256Digest::of_bytes(&bytes) != artifact.sha256() {
        return Err(LoweringError::ArtifactDigestMismatch {
            instance: instance.clone(),
        });
    }
    Ok(bytes)
}

fn lower_input_bindings(
    instance: &InstanceId,
    manifest: &ModuleManifest,
    route_sources: &BTreeMap<(InstanceId, FieldName), (InstanceId, FieldName)>,
) -> Result<Vec<CoreInputBinding>, LoweringError> {
    let mut bindings = Vec::with_capacity(manifest.inputs().len());
    for input in manifest.inputs() {
        let key = (instance.clone(), input.name().clone());
        let Some((source_instance, source_output)) = route_sources.get(&key) else {
            return Err(LoweringError::UnboundInput {
                instance: instance.clone(),
                input: input.name().clone(),
            });
        };
        bindings.push(CoreInputBinding::new(
            input.name().clone(),
            source_instance.clone(),
            source_output.clone(),
        ));
    }
    bindings.sort_by(|left, right| left.input().cmp(right.input()));
    Ok(bindings)
}

fn lower_state_slots(
    instance: &InstanceId,
    manifest: &ModuleManifest,
    registry: &DefinitionRegistry,
) -> Result<Vec<CoreStateSlot>, LoweringError> {
    let mut state_slots = Vec::with_capacity(manifest.state_slots().len());
    for slot in manifest.state_slots() {
        let descriptor = registry.state(slot.ownership().state()).ok_or_else(|| {
            LoweringError::InvalidDerivedProgram {
                message: format!(
                    "verified state '{}' is missing from registry",
                    slot.ownership().state()
                ),
            }
        })?;
        reject_named_type(instance, descriptor.value_type(), "state")?;
        state_slots.push(CoreStateSlot::new(
            slot.name().clone(),
            slot.ownership().state().clone(),
            descriptor.value_type().clone(),
        ));
    }
    state_slots.sort_by(|left, right| left.name().cmp(right.name()));
    Ok(state_slots)
}

fn validate_reference_module(
    instance: &InstanceId,
    core: &CoreModule,
    manifest: &ModuleManifest,
    registry: &DefinitionRegistry,
) -> Result<(), LoweringError> {
    validate_reference_interface(instance, core, manifest)?;
    let value_types =
        core.infer_value_types()
            .map_err(|error| LoweringError::InvalidCoreArtifact {
                instance: instance.clone(),
                message: error.to_string(),
            })?;
    validate_reference_operations(instance, core, manifest, registry, &value_types)
}

fn validate_reference_interface(
    instance: &InstanceId,
    core: &CoreModule,
    manifest: &ModuleManifest,
) -> Result<(), LoweringError> {
    if core.inputs().len() != manifest.inputs().len()
        || core.outputs().len() != manifest.outputs().len()
    {
        return Err(LoweringError::InterfaceMismatch {
            instance: instance.clone(),
            message: "input/output counts differ from the module manifest".to_owned(),
        });
    }
    for (core_input, manifest_input) in core.inputs().iter().zip(manifest.inputs()) {
        if core_input.name() != manifest_input.name()
            || core_input.value_type() != manifest_input.value_type()
        {
            return Err(LoweringError::InterfaceMismatch {
                instance: instance.clone(),
                message: format!("input '{}' differs from manifest", manifest_input.name()),
            });
        }
        reject_named_type(instance, core_input.value_type(), "input")?;
    }
    for (core_output, manifest_output) in core.outputs().iter().zip(manifest.outputs()) {
        if core_output.name() != manifest_output.name()
            || core_output.value_type() != manifest_output.value_type()
        {
            return Err(LoweringError::InterfaceMismatch {
                instance: instance.clone(),
                message: format!("output '{}' differs from manifest", manifest_output.name()),
            });
        }
        reject_named_type(instance, core_output.value_type(), "output")?;
    }
    Ok(())
}

fn validate_reference_operations(
    instance: &InstanceId,
    core: &CoreModule,
    manifest: &ModuleManifest,
    registry: &DefinitionRegistry,
    value_types: &BTreeMap<CoreValueId, ValueType>,
) -> Result<(), LoweringError> {
    let block = &core.region().blocks()[0];
    for operation in block.operations() {
        match operation {
            CoreOperation::StateRead {
                slot, value_type, ..
            } => validate_state_read(instance, manifest, registry, slot, value_type)?,
            CoreOperation::StateWrite { slot, value } => {
                validate_state_write(instance, manifest, registry, value_types, slot, *value)?;
            }
            CoreOperation::EffectCall {
                effect,
                arguments,
                results,
            } => validate_effect_call(
                instance,
                manifest,
                registry,
                value_types,
                effect,
                arguments,
                results,
            )?,
            CoreOperation::Const {
                value_type, value, ..
            } => validate_constant(instance, value_type, value)?,
            CoreOperation::Identity { .. }
            | CoreOperation::AddI64 { .. }
            | CoreOperation::ConcatText { .. }
            | CoreOperation::ListPushBoundedDropOldest { .. } => {}
        }
    }
    Ok(())
}

fn validate_state_read(
    instance: &InstanceId,
    manifest: &ModuleManifest,
    registry: &DefinitionRegistry,
    slot: &FieldName,
    value_type: &ValueType,
) -> Result<(), LoweringError> {
    let state_type = state_slot_type(manifest, registry, instance, slot)?;
    if state_type != value_type {
        return Err(LoweringError::StateTypeMismatch {
            instance: instance.clone(),
            slot: slot.clone(),
        });
    }
    reject_named_type(instance, value_type, "state read")
}

fn validate_state_write(
    instance: &InstanceId,
    manifest: &ModuleManifest,
    registry: &DefinitionRegistry,
    value_types: &BTreeMap<CoreValueId, ValueType>,
    slot: &FieldName,
    value: CoreValueId,
) -> Result<(), LoweringError> {
    let state_type = state_slot_type(manifest, registry, instance, slot)?;
    let actual = value_types
        .get(&value)
        .ok_or_else(|| LoweringError::InvalidCoreArtifact {
            instance: instance.clone(),
            message: format!("state write references undefined value '{value}'"),
        })?;
    if actual != state_type {
        return Err(LoweringError::StateTypeMismatch {
            instance: instance.clone(),
            slot: slot.clone(),
        });
    }
    reject_named_type(instance, state_type, "state write")
}

fn validate_effect_call(
    instance: &InstanceId,
    manifest: &ModuleManifest,
    registry: &DefinitionRegistry,
    value_types: &BTreeMap<CoreValueId, ValueType>,
    effect: &EffectRef,
    arguments: &[CoreValueId],
    results: &[CoreEffectResult],
) -> Result<(), LoweringError> {
    if !manifest.declares_effect(effect) {
        return Err(LoweringError::UndeclaredEffect {
            instance: instance.clone(),
            effect: effect.clone(),
        });
    }
    let effect_descriptor =
        registry
            .effect(effect)
            .ok_or_else(|| LoweringError::EffectContractMismatch {
                instance: instance.clone(),
                effect: effect.clone(),
                message: "effect definition is missing from the registry".to_owned(),
            })?;
    let contract = registry
        .contract(effect_descriptor.contract())
        .ok_or_else(|| LoweringError::EffectContractMismatch {
            instance: instance.clone(),
            effect: effect.clone(),
            message: "effect contract is missing from the registry".to_owned(),
        })?;
    if arguments.len() != contract.inputs().len() || results.len() != contract.outputs().len() {
        return Err(LoweringError::EffectContractMismatch {
            instance: instance.clone(),
            effect: effect.clone(),
            message: "argument/result counts differ from effect contract".to_owned(),
        });
    }
    validate_effect_arguments(instance, effect, arguments, contract.inputs(), value_types)?;
    validate_effect_results(instance, effect, results, contract.outputs())
}

fn validate_effect_arguments(
    instance: &InstanceId,
    effect: &EffectRef,
    arguments: &[CoreValueId],
    fields: &[smi_ir::ContractField],
    value_types: &BTreeMap<CoreValueId, ValueType>,
) -> Result<(), LoweringError> {
    for (argument, field) in arguments.iter().zip(fields) {
        let actual =
            value_types
                .get(argument)
                .ok_or_else(|| LoweringError::InvalidCoreArtifact {
                    instance: instance.clone(),
                    message: format!("effect argument references undefined value '{argument}'"),
                })?;
        if actual != field.value_type() {
            return Err(LoweringError::EffectContractMismatch {
                instance: instance.clone(),
                effect: effect.clone(),
                message: format!("input '{}' type differs", field.name()),
            });
        }
        reject_named_type(instance, field.value_type(), "effect input")?;
    }
    Ok(())
}

fn validate_effect_results(
    instance: &InstanceId,
    effect: &EffectRef,
    results: &[CoreEffectResult],
    fields: &[smi_ir::ContractField],
) -> Result<(), LoweringError> {
    for (result, field) in results.iter().zip(fields) {
        if result.value_type() != field.value_type() {
            return Err(LoweringError::EffectContractMismatch {
                instance: instance.clone(),
                effect: effect.clone(),
                message: format!("output '{}' type differs", field.name()),
            });
        }
        reject_named_type(instance, field.value_type(), "effect output")?;
    }
    Ok(())
}

fn validate_constant(
    instance: &InstanceId,
    value_type: &ValueType,
    value: &smi_ir::RuntimeValue,
) -> Result<(), LoweringError> {
    reject_named_type(instance, value_type, "constant")?;
    if !value.matches_type(value_type) {
        return Err(LoweringError::InvalidCoreArtifact {
            instance: instance.clone(),
            message: "constant does not match declared type".to_owned(),
        });
    }
    Ok(())
}

fn state_slot_type<'a>(
    manifest: &ModuleManifest,
    registry: &'a DefinitionRegistry,
    instance: &InstanceId,
    slot: &FieldName,
) -> Result<&'a ValueType, LoweringError> {
    let manifest_slot =
        manifest
            .state_slot(slot)
            .ok_or_else(|| LoweringError::UnknownStateSlot {
                instance: instance.clone(),
                slot: slot.clone(),
            })?;
    let descriptor = registry
        .state(manifest_slot.ownership().state())
        .expect("verification guarantees state definition existence");
    Ok(descriptor.value_type())
}

fn reject_named_type(
    instance: &InstanceId,
    value_type: &ValueType,
    context: &str,
) -> Result<(), LoweringError> {
    if contains_named_type(value_type) {
        return Err(LoweringError::UnsupportedReferenceType {
            instance: instance.clone(),
            context: context.to_owned(),
        });
    }
    Ok(())
}

fn contains_named_type(value_type: &ValueType) -> bool {
    match value_type {
        ValueType::Named(_) => true,
        ValueType::List(inner) | ValueType::Option(inner) => contains_named_type(inner),
        ValueType::Result { ok, err } => contains_named_type(ok) || contains_named_type(err),
        ValueType::Map { key, value } => contains_named_type(key) || contains_named_type(value),
        ValueType::Tuple(items) => items.iter().any(contains_named_type),
        ValueType::Record(fields) => fields
            .iter()
            .any(|field| contains_named_type(field.value_type())),
        ValueType::Unit
        | ValueType::Bool
        | ValueType::I64
        | ValueType::U64
        | ValueType::F64
        | ValueType::Bytes
        | ValueType::Text => false,
    }
}

fn route_source_index(
    graph: &SystemGraph,
) -> BTreeMap<(InstanceId, FieldName), (InstanceId, FieldName)> {
    graph
        .routes()
        .iter()
        .map(|route| {
            (
                (route.to().instance().clone(), route.to().port().clone()),
                (route.from().instance().clone(), route.from().port().clone()),
            )
        })
        .collect()
}

fn topological_dataflow_order(graph: &SystemGraph) -> Result<Vec<InstanceId>, LoweringError> {
    let mut indegree = graph
        .instances()
        .iter()
        .map(|instance| (instance.id().clone(), 0_usize))
        .collect::<BTreeMap<_, _>>();
    let mut adjacency = graph
        .instances()
        .iter()
        .map(|instance| (instance.id().clone(), BTreeSet::new()))
        .collect::<BTreeMap<_, _>>();

    for route in graph.routes() {
        let source = route.from().instance().clone();
        let destination = route.to().instance().clone();
        if adjacency
            .get_mut(&source)
            .expect("verified source instance")
            .insert(destination.clone())
        {
            *indegree
                .get_mut(&destination)
                .expect("verified destination instance") += 1;
        }
    }

    let mut ready = indegree
        .iter()
        .filter_map(|(instance, degree)| (*degree == 0).then_some(instance.clone()))
        .collect::<BTreeSet<_>>();
    let mut order = Vec::with_capacity(indegree.len());
    while let Some(instance) = ready.pop_first() {
        order.push(instance.clone());
        for destination in adjacency
            .get(&instance)
            .expect("every instance has adjacency entry")
        {
            let remaining = indegree
                .get_mut(destination)
                .expect("every destination has indegree entry");
            *remaining -= 1;
            if *remaining == 0 {
                ready.insert(destination.clone());
            }
        }
    }
    if order.len() == indegree.len() {
        Ok(order)
    } else {
        Err(LoweringError::DataflowCycle)
    }
}
