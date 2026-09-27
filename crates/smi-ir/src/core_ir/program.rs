use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::artifact::{ArtifactRef, Sha256Digest};
use crate::graph::{GraphRevision, InstanceId};
use crate::identity::{EffectRef, StateRef};
use crate::module_manifest::ModuleKey;
use crate::system_wire::{decode_document, encode_document, ensure_canonical, SystemWireError};
use crate::types::{FieldName, ValueType};

use super::module::{CoreIrError, CoreModule, CoreOperation, CoreValueId};

const CORE_PROGRAM_DOCUMENT_KIND: &str = "core_program";
const CORE_PROGRAM_DOCUMENT_SCHEMA: u16 = 1;
const MAX_CORE_INSTANCES: usize = 100_000;

/// Route-derived input source in a lowered execution program.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreInputBinding {
    input: FieldName,
    source_instance: InstanceId,
    source_output: FieldName,
}

impl CoreInputBinding {
    #[must_use]
    pub const fn new(
        input: FieldName,
        source_instance: InstanceId,
        source_output: FieldName,
    ) -> Self {
        Self {
            input,
            source_instance,
            source_output,
        }
    }

    #[must_use]
    pub const fn input(&self) -> &FieldName {
        &self.input
    }

    #[must_use]
    pub const fn source_instance(&self) -> &InstanceId {
        &self.source_instance
    }

    #[must_use]
    pub const fn source_output(&self) -> &FieldName {
        &self.source_output
    }
}

/// Fully resolved instance-local state cell contract carried into the reference runtime.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreStateSlot {
    name: FieldName,
    state: StateRef,
    value_type: ValueType,
}

impl CoreStateSlot {
    #[must_use]
    pub const fn new(name: FieldName, state: StateRef, value_type: ValueType) -> Self {
        Self {
            name,
            state,
            value_type,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &FieldName {
        &self.name
    }

    #[must_use]
    pub const fn state(&self) -> &StateRef {
        &self.state
    }

    #[must_use]
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }
}

/// One module instance after verification, artifact resolution, and reference lowering.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreInstance {
    id: InstanceId,
    module: ModuleKey,
    implementation: ArtifactRef,
    implementation_ir: CoreModule,
    input_bindings: Vec<CoreInputBinding>,
    state_slots: Vec<CoreStateSlot>,
    granted_effects: Vec<EffectRef>,
}

impl CoreInstance {
    #[allow(clippy::too_many_arguments)]
    #[must_use]
    pub const fn new(
        id: InstanceId,
        module: ModuleKey,
        implementation: ArtifactRef,
        implementation_ir: CoreModule,
        input_bindings: Vec<CoreInputBinding>,
        state_slots: Vec<CoreStateSlot>,
        granted_effects: Vec<EffectRef>,
    ) -> Self {
        Self {
            id,
            module,
            implementation,
            implementation_ir,
            input_bindings,
            state_slots,
            granted_effects,
        }
    }

    #[must_use]
    pub const fn id(&self) -> &InstanceId {
        &self.id
    }

    #[must_use]
    pub const fn module(&self) -> &ModuleKey {
        &self.module
    }

    #[must_use]
    pub const fn implementation(&self) -> &ArtifactRef {
        &self.implementation
    }

    #[must_use]
    pub const fn implementation_ir(&self) -> &CoreModule {
        &self.implementation_ir
    }

    #[must_use]
    pub fn input_bindings(&self) -> &[CoreInputBinding] {
        &self.input_bindings
    }

    #[must_use]
    pub fn state_slots(&self) -> &[CoreStateSlot] {
        &self.state_slots
    }

    #[must_use]
    pub fn state_slot(&self, name: &FieldName) -> Option<&CoreStateSlot> {
        self.state_slots
            .binary_search_by(|slot| slot.name.cmp(name))
            .ok()
            .map(|index| &self.state_slots[index])
    }

    #[must_use]
    pub fn granted_effects(&self) -> &[EffectRef] {
        &self.granted_effects
    }

    #[must_use]
    pub fn effect_is_granted(&self, effect: &EffectRef) -> bool {
        self.granted_effects.binary_search(effect).is_ok()
    }
}

/// Derived, executable Core IR for one exact System IR graph revision.
///
/// Instance order is a deterministic topological execution order. This object is an execution
/// artifact, never a second structural authority.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreProgram {
    source_revision: GraphRevision,
    instances: Vec<CoreInstance>,
}

impl CoreProgram {
    #[must_use]
    pub const fn new(source_revision: GraphRevision, instances: Vec<CoreInstance>) -> Self {
        Self {
            source_revision,
            instances,
        }
    }

    #[must_use]
    pub const fn source_revision(&self) -> &GraphRevision {
        &self.source_revision
    }

    #[must_use]
    pub fn instances(&self) -> &[CoreInstance] {
        &self.instances
    }

    #[must_use]
    pub fn instance(&self, id: &InstanceId) -> Option<&CoreInstance> {
        self.instances.iter().find(|instance| instance.id() == id)
    }

    /// Validates the self-contained execution artifact without consulting System IR.
    ///
    /// # Errors
    /// Returns [`CoreIrError`] when execution order, bindings, or embedded Core modules are invalid.
    pub fn validate(&self) -> Result<(), CoreIrError> {
        if self.instances.len() > MAX_CORE_INSTANCES {
            return Err(CoreIrError::TooManyInstances);
        }
        let mut completed: BTreeMap<InstanceId, &CoreInstance> = BTreeMap::new();
        for instance in &self.instances {
            if completed.contains_key(instance.id()) {
                return Err(CoreIrError::InvalidProgram {
                    message: format!("duplicate Core instance '{}'", instance.id()),
                });
            }
            instance.implementation_ir.validate()?;
            validate_core_instance(instance, &completed)?;
            completed.insert(instance.id().clone(), instance);
        }
        Ok(())
    }

    /// Returns the content digest of the exact canonical execution artifact.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when validation or serialization fails.
    pub fn digest(&self) -> Result<Sha256Digest, SystemWireError> {
        self.to_canonical_bytes()
            .map(|bytes| Sha256Digest::of_bytes(&bytes))
    }

    /// Encodes a derived Core program for reproducible inspection/replay.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when validation or serialization fails.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, SystemWireError> {
        self.validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        encode_document(
            CORE_PROGRAM_DOCUMENT_KIND,
            CORE_PROGRAM_DOCUMENT_SCHEMA,
            self,
        )
    }

    /// Decodes one canonical derived Core program.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] for malformed, unsupported, oversized, non-canonical, or invalid bytes.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, SystemWireError> {
        let value: Self = decode_document(
            CORE_PROGRAM_DOCUMENT_KIND,
            CORE_PROGRAM_DOCUMENT_SCHEMA,
            bytes,
        )?;
        value
            .validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        ensure_canonical(
            CORE_PROGRAM_DOCUMENT_KIND,
            CORE_PROGRAM_DOCUMENT_SCHEMA,
            &value,
            bytes,
        )?;
        Ok(value)
    }
}

fn validate_core_instance(
    instance: &CoreInstance,
    completed: &BTreeMap<InstanceId, &CoreInstance>,
) -> Result<(), CoreIrError> {
    validate_implementation_artifact(instance)?;
    let value_types = instance.implementation_ir.infer_value_types()?;
    validate_state_and_effect_operations(instance, &value_types)?;
    validate_input_bindings(instance, completed)?;
    validate_state_slots(instance)?;
    validate_effect_grants(instance)
}

fn validate_implementation_artifact(instance: &CoreInstance) -> Result<(), CoreIrError> {
    let implementation_bytes =
        instance
            .implementation_ir
            .to_canonical_bytes()
            .map_err(|error| CoreIrError::InvalidProgram {
                message: format!(
                    "cannot encode embedded Core module for '{}': {error}",
                    instance.id
                ),
            })?;
    if implementation_bytes.len() as u64 != instance.implementation.size_bytes()
        || &Sha256Digest::of_bytes(&implementation_bytes) != instance.implementation.sha256()
    {
        return Err(CoreIrError::InvalidProgram {
            message: format!(
                "embedded Core module for '{}' does not match its pinned implementation artifact",
                instance.id
            ),
        });
    }
    Ok(())
}

fn validate_state_and_effect_operations(
    instance: &CoreInstance,
    value_types: &BTreeMap<CoreValueId, ValueType>,
) -> Result<(), CoreIrError> {
    for operation in instance.implementation_ir().region().blocks()[0].operations() {
        match operation {
            CoreOperation::StateRead {
                slot, value_type, ..
            } => {
                let Some(state_slot) = instance
                    .state_slots
                    .iter()
                    .find(|candidate| candidate.name() == slot)
                else {
                    return Err(CoreIrError::InvalidProgram {
                        message: format!(
                            "Core module '{}' reads undeclared state slot '{slot}'",
                            instance.id
                        ),
                    });
                };
                if state_slot.value_type() != value_type {
                    return Err(CoreIrError::InvalidProgram {
                        message: format!(
                            "Core module '{}' state slot '{slot}' type does not match read operation",
                            instance.id
                        ),
                    });
                }
            }
            CoreOperation::StateWrite { slot, value } => {
                let Some(state_slot) = instance
                    .state_slots
                    .iter()
                    .find(|candidate| candidate.name() == slot)
                else {
                    return Err(CoreIrError::InvalidProgram {
                        message: format!(
                            "Core module '{}' writes undeclared state slot '{slot}'",
                            instance.id
                        ),
                    });
                };
                if value_types.get(value) != Some(state_slot.value_type()) {
                    return Err(CoreIrError::InvalidProgram {
                        message: format!(
                            "Core module '{}' state slot '{slot}' type does not match write value",
                            instance.id
                        ),
                    });
                }
            }
            CoreOperation::EffectCall { effect, .. } => {
                if instance.granted_effects.binary_search(effect).is_err() {
                    return Err(CoreIrError::InvalidProgram {
                        message: format!(
                            "Core module '{}' invokes effect '{effect}' without a compiled grant",
                            instance.id
                        ),
                    });
                }
            }
            CoreOperation::Const { .. }
            | CoreOperation::Identity { .. }
            | CoreOperation::AddI64 { .. }
            | CoreOperation::ConcatText { .. }
            | CoreOperation::ListPushBoundedDropOldest { .. } => {}
        }
    }
    Ok(())
}

fn validate_input_bindings(
    instance: &CoreInstance,
    completed: &BTreeMap<InstanceId, &CoreInstance>,
) -> Result<(), CoreIrError> {
    let mut previous_input: Option<&FieldName> = None;
    let mut bound_inputs = BTreeSet::new();

    for binding in &instance.input_bindings {
        if let Some(previous) = previous_input {
            if previous >= &binding.input {
                return Err(CoreIrError::InvalidProgram {
                    message: format!(
                        "Core input bindings for '{}' are not canonical",
                        instance.id
                    ),
                });
            }
        }
        previous_input = Some(&binding.input);
        bound_inputs.insert(binding.input.clone());

        let Some(source) = completed.get(&binding.source_instance) else {
            return Err(CoreIrError::InvalidProgram {
                message: format!(
                    "Core input '{}.{}' references source '{}' that does not precede it",
                    instance.id, binding.input, binding.source_instance
                ),
            });
        };
        let Some(source_output) = source
            .implementation_ir()
            .outputs()
            .iter()
            .find(|output| output.name() == &binding.source_output)
        else {
            return Err(CoreIrError::InvalidProgram {
                message: format!(
                    "Core input '{}.{}' references missing source output '{}.{}'",
                    instance.id, binding.input, binding.source_instance, binding.source_output
                ),
            });
        };
        let Some(input) = instance
            .implementation_ir()
            .inputs()
            .iter()
            .find(|input| input.name() == &binding.input)
        else {
            return Err(CoreIrError::InvalidProgram {
                message: format!(
                    "Core binding references missing input '{}.{}'",
                    instance.id, binding.input
                ),
            });
        };
        if source_output.value_type() != input.value_type() {
            return Err(CoreIrError::InvalidProgram {
                message: format!(
                    "Core route type mismatch for '{}.{}'",
                    instance.id, binding.input
                ),
            });
        }
    }

    if bound_inputs.len() != instance.implementation_ir().inputs().len() {
        return Err(CoreIrError::InvalidProgram {
            message: format!("Core instance '{}' has unbound inputs", instance.id),
        });
    }
    Ok(())
}

fn validate_state_slots(instance: &CoreInstance) -> Result<(), CoreIrError> {
    let mut previous_state: Option<&FieldName> = None;
    for slot in &instance.state_slots {
        if let Some(previous) = previous_state {
            if previous >= &slot.name {
                return Err(CoreIrError::InvalidProgram {
                    message: format!("Core state slots for '{}' are not canonical", instance.id),
                });
            }
        }
        previous_state = Some(&slot.name);
        slot.value_type
            .validate()
            .map_err(|error| CoreIrError::InvalidProgram {
                message: error.to_string(),
            })?;
    }
    Ok(())
}

fn validate_effect_grants(instance: &CoreInstance) -> Result<(), CoreIrError> {
    if instance
        .granted_effects
        .windows(2)
        .all(|window| window[0] < window[1])
    {
        Ok(())
    } else {
        Err(CoreIrError::InvalidProgram {
            message: format!("Core effect grants for '{}' are not canonical", instance.id),
        })
    }
}
