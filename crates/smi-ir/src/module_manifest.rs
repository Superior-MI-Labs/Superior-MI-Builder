use core::fmt;
use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use crate::artifact::{ArtifactRef, Sha256Digest};
use crate::descriptors::StateOwnershipDescriptor;
use crate::identity::{CapabilityRef, EffectRef, ModuleId, ModuleRef, SemanticVersion};
use crate::system_wire::{decode_document, encode_document, ensure_canonical, SystemWireError};
use crate::types::{FieldName, TypeError, ValueType};

const MODULE_DOCUMENT_KIND: &str = "module_manifest";
const MODULE_DOCUMENT_SCHEMA: u16 = 1;
const MAX_PORTS_PER_DIRECTION: usize = 4096;
const MAX_REFERENCES_PER_KIND: usize = 4096;
const MAX_ARTIFACTS: usize = 4096;

/// Error returned when a module manifest violates local structural invariants.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModuleManifestError {
    NoArtifacts,
    TooManyArtifacts,
    TooManyPorts,
    TooManyReferences,
    DuplicateArtifact { name: String },
    DuplicateInput { port: String },
    DuplicateOutput { port: String },
    DuplicateProvidedCapability { capability: String },
    DuplicateRequirementSlot { slot: String },
    DuplicateEffect { effect: String },
    DuplicateStateSlot { slot: String },
    NonCanonicalOrder,
    InvalidType(TypeError),
}

impl fmt::Display for ModuleManifestError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoArtifacts => {
                formatter.write_str("module manifest must pin at least one immutable artifact")
            }
            Self::TooManyArtifacts => {
                formatter.write_str("module manifest contains too many artifacts")
            }
            Self::TooManyPorts => formatter.write_str("module manifest contains too many ports"),
            Self::TooManyReferences => {
                formatter.write_str("module manifest contains too many semantic references")
            }
            Self::DuplicateArtifact { name } => {
                write!(formatter, "duplicate artifact binding '{name}'")
            }
            Self::DuplicateInput { port } => write!(formatter, "duplicate input port '{port}'"),
            Self::DuplicateOutput { port } => write!(formatter, "duplicate output port '{port}'"),
            Self::DuplicateProvidedCapability { capability } => {
                write!(formatter, "duplicate provided capability '{capability}'")
            }
            Self::DuplicateRequirementSlot { slot } => {
                write!(formatter, "duplicate capability requirement slot '{slot}'")
            }
            Self::DuplicateEffect { effect } => {
                write!(formatter, "duplicate declared effect '{effect}'")
            }
            Self::DuplicateStateSlot { slot } => write!(formatter, "duplicate state slot '{slot}'"),
            Self::NonCanonicalOrder => {
                formatter.write_str("module manifest sequence is not in canonical order")
            }
            Self::InvalidType(error) => write!(formatter, "invalid module port type: {error}"),
        }
    }
}

impl std::error::Error for ModuleManifestError {}

impl From<TypeError> for ModuleManifestError {
    fn from(value: TypeError) -> Self {
        Self::InvalidType(value)
    }
}

/// Named immutable artifact pinned by a module manifest.
///
/// Roles such as `implementation`, `weights`, `tokenizer`, or `config` are ordinary canonical field
/// names. Their meaning belongs to the consuming module/runtime contract, not to the universal IR.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactBinding {
    name: FieldName,
    artifact: ArtifactRef,
}

impl ArtifactBinding {
    #[must_use]
    pub const fn new(name: FieldName, artifact: ArtifactRef) -> Self {
        Self { name, artifact }
    }

    #[must_use]
    pub const fn name(&self) -> &FieldName {
        &self.name
    }

    #[must_use]
    pub const fn artifact(&self) -> &ArtifactRef {
        &self.artifact
    }
}

/// One typed dataflow port exposed by a module implementation.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PortDescriptor {
    name: FieldName,
    value_type: ValueType,
}

impl PortDescriptor {
    /// Creates a validated port descriptor.
    ///
    /// # Errors
    /// Returns [`TypeError`] when the structural value type is invalid.
    pub fn new(name: FieldName, value_type: ValueType) -> Result<Self, TypeError> {
        value_type.validate()?;
        Ok(Self { name, value_type })
    }

    #[must_use]
    pub const fn name(&self) -> &FieldName {
        &self.name
    }

    #[must_use]
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }
}

/// Named dependency slot requiring a provider-independent capability.
///
/// Slot identity is separate from capability identity so a module can depend on the same capability
/// more than once for distinct roles without inventing fake capability names.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityRequirement {
    slot: FieldName,
    capability: CapabilityRef,
}

impl CapabilityRequirement {
    #[must_use]
    pub const fn new(slot: FieldName, capability: CapabilityRef) -> Self {
        Self { slot, capability }
    }

    #[must_use]
    pub const fn slot(&self) -> &FieldName {
        &self.slot
    }

    #[must_use]
    pub const fn capability(&self) -> &CapabilityRef {
        &self.capability
    }
}

/// Named instance-local state slot owned by each instance of a module manifest.
///
/// The contained state definition supplies the value contract. Runtime identity is scoped by the
/// module instance plus this slot name, so two instances of the same module do not alias state.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StateSlot {
    name: FieldName,
    ownership: StateOwnershipDescriptor,
}

impl StateSlot {
    #[must_use]
    pub const fn new(name: FieldName, ownership: StateOwnershipDescriptor) -> Self {
        Self { name, ownership }
    }

    #[must_use]
    pub const fn name(&self) -> &FieldName {
        &self.name
    }

    #[must_use]
    pub const fn ownership(&self) -> &StateOwnershipDescriptor {
        &self.ownership
    }
}

/// Exact immutable identity of a registered module manifest.
///
/// A semantic module reference is insufficient for reproducibility by itself because a broken
/// registry could reuse a version number for different bytes. The digest pins the manifest.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleKey {
    module: ModuleRef,
    manifest_sha256: Sha256Digest,
}

impl ModuleKey {
    #[must_use]
    pub const fn new(module: ModuleRef, manifest_sha256: Sha256Digest) -> Self {
        Self {
            module,
            manifest_sha256,
        }
    }

    #[must_use]
    pub const fn module(&self) -> &ModuleRef {
        &self.module
    }

    #[must_use]
    pub const fn manifest_sha256(&self) -> &Sha256Digest {
        &self.manifest_sha256
    }
}

/// Human-readable exact module identity for diagnostics and logs.
///
/// This representation is deliberately separate from canonical System IR serialization. The
/// semantic module reference and manifest digest are both included so diagnostics never collapse
/// distinct immutable module manifests that reuse the same semantic reference.
impl fmt::Display for ModuleKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}#{}", self.module, self.manifest_sha256)
    }
}

/// Immutable structural description of one module implementation version.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ModuleManifest {
    id: ModuleId,
    version: SemanticVersion,
    artifacts: Vec<ArtifactBinding>,
    inputs: Vec<PortDescriptor>,
    outputs: Vec<PortDescriptor>,
    provides: Vec<CapabilityRef>,
    requires: Vec<CapabilityRequirement>,
    effects: Vec<EffectRef>,
    state_slots: Vec<StateSlot>,
}

impl ModuleManifest {
    /// Creates a canonical validated module manifest.
    ///
    /// All set-like sequences are sorted by semantic identity. Duplicate entries are rejected
    /// instead of silently deduplicated so malformed producer behavior remains observable.
    ///
    /// # Errors
    /// Returns [`ModuleManifestError`] for invalid port types, duplicate entries, missing artifacts,
    /// or R1 size limits.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: ModuleId,
        version: SemanticVersion,
        mut artifacts: Vec<ArtifactBinding>,
        mut inputs: Vec<PortDescriptor>,
        mut outputs: Vec<PortDescriptor>,
        mut provides: Vec<CapabilityRef>,
        mut requires: Vec<CapabilityRequirement>,
        mut effects: Vec<EffectRef>,
        mut state_slots: Vec<StateSlot>,
    ) -> Result<Self, ModuleManifestError> {
        artifacts.sort_by(|left, right| left.name.cmp(&right.name));
        inputs.sort_by(|left, right| left.name.cmp(&right.name));
        outputs.sort_by(|left, right| left.name.cmp(&right.name));
        provides.sort();
        requires.sort_by(|left, right| left.slot.cmp(&right.slot));
        effects.sort();
        state_slots.sort_by(|left, right| left.name.cmp(&right.name));

        let manifest = Self {
            id,
            version,
            artifacts,
            inputs,
            outputs,
            provides,
            requires,
            effects,
            state_slots,
        };
        manifest.validate()?;
        Ok(manifest)
    }

    #[must_use]
    pub const fn id(&self) -> &ModuleId {
        &self.id
    }

    #[must_use]
    pub const fn version(&self) -> SemanticVersion {
        self.version
    }

    #[must_use]
    pub fn reference(&self) -> ModuleRef {
        ModuleRef::new(self.id.clone(), self.version)
    }

    #[must_use]
    pub fn artifacts(&self) -> &[ArtifactBinding] {
        &self.artifacts
    }

    #[must_use]
    pub fn inputs(&self) -> &[PortDescriptor] {
        &self.inputs
    }

    #[must_use]
    pub fn outputs(&self) -> &[PortDescriptor] {
        &self.outputs
    }

    #[must_use]
    pub fn provides(&self) -> &[CapabilityRef] {
        &self.provides
    }

    #[must_use]
    pub fn requires(&self) -> &[CapabilityRequirement] {
        &self.requires
    }

    #[must_use]
    pub fn effects(&self) -> &[EffectRef] {
        &self.effects
    }

    #[must_use]
    pub fn state_slots(&self) -> &[StateSlot] {
        &self.state_slots
    }

    /// Returns the exact content identity of this manifest.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when canonical serialization fails.
    pub fn key(&self) -> Result<ModuleKey, SystemWireError> {
        let bytes = self.to_canonical_bytes()?;
        Ok(ModuleKey::new(
            self.reference(),
            Sha256Digest::of_bytes(&bytes),
        ))
    }

    /// Encodes the manifest into the canonical System IR document representation.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when the manifest is invalid or serialization fails.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, SystemWireError> {
        self.validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        encode_document(MODULE_DOCUMENT_KIND, MODULE_DOCUMENT_SCHEMA, self)
    }

    /// Decodes one canonical module manifest document.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] for invalid, unsupported, non-canonical, or oversized input.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, SystemWireError> {
        let value: Self = decode_document(MODULE_DOCUMENT_KIND, MODULE_DOCUMENT_SCHEMA, bytes)?;
        value
            .validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        ensure_canonical(MODULE_DOCUMENT_KIND, MODULE_DOCUMENT_SCHEMA, &value, bytes)?;
        Ok(value)
    }

    /// Re-validates a manifest after deserialization.
    ///
    /// # Errors
    /// Returns [`ModuleManifestError`] when ordering, uniqueness, size, or type invariants fail.
    pub fn validate(&self) -> Result<(), ModuleManifestError> {
        if self.artifacts.is_empty() {
            return Err(ModuleManifestError::NoArtifacts);
        }
        if self.artifacts.len() > MAX_ARTIFACTS {
            return Err(ModuleManifestError::TooManyArtifacts);
        }
        if self.inputs.len() > MAX_PORTS_PER_DIRECTION
            || self.outputs.len() > MAX_PORTS_PER_DIRECTION
        {
            return Err(ModuleManifestError::TooManyPorts);
        }
        if self.provides.len() > MAX_REFERENCES_PER_KIND
            || self.requires.len() > MAX_REFERENCES_PER_KIND
            || self.effects.len() > MAX_REFERENCES_PER_KIND
            || self.state_slots.len() > MAX_REFERENCES_PER_KIND
        {
            return Err(ModuleManifestError::TooManyReferences);
        }

        validate_named_artifacts(&self.artifacts)?;
        validate_ports(&self.inputs, true)?;
        validate_ports(&self.outputs, false)?;
        validate_unique_sorted(
            &self.provides,
            std::string::ToString::to_string,
            |capability| ModuleManifestError::DuplicateProvidedCapability { capability },
        )?;
        validate_requirements(&self.requires)?;
        validate_unique_sorted(&self.effects, std::string::ToString::to_string, |effect| {
            ModuleManifestError::DuplicateEffect { effect }
        })?;
        validate_state_slots(&self.state_slots)?;
        Ok(())
    }

    #[must_use]
    pub fn artifact(&self, name: &FieldName) -> Option<&ArtifactBinding> {
        self.artifacts
            .binary_search_by(|binding| binding.name.cmp(name))
            .ok()
            .map(|index| &self.artifacts[index])
    }

    #[must_use]
    pub fn input(&self, name: &FieldName) -> Option<&PortDescriptor> {
        self.inputs
            .binary_search_by(|port| port.name.cmp(name))
            .ok()
            .map(|index| &self.inputs[index])
    }

    #[must_use]
    pub fn output(&self, name: &FieldName) -> Option<&PortDescriptor> {
        self.outputs
            .binary_search_by(|port| port.name.cmp(name))
            .ok()
            .map(|index| &self.outputs[index])
    }

    #[must_use]
    pub fn requirement(&self, slot: &FieldName) -> Option<&CapabilityRequirement> {
        self.requires
            .binary_search_by(|requirement| requirement.slot.cmp(slot))
            .ok()
            .map(|index| &self.requires[index])
    }

    #[must_use]
    pub fn state_slot(&self, name: &FieldName) -> Option<&StateSlot> {
        self.state_slots
            .binary_search_by(|slot| slot.name.cmp(name))
            .ok()
            .map(|index| &self.state_slots[index])
    }

    #[must_use]
    pub fn provides_capability(&self, capability: &CapabilityRef) -> bool {
        self.provides.binary_search(capability).is_ok()
    }

    #[must_use]
    pub fn declares_effect(&self, effect: &EffectRef) -> bool {
        self.effects.binary_search(effect).is_ok()
    }
}

fn validate_named_artifacts(artifacts: &[ArtifactBinding]) -> Result<(), ModuleManifestError> {
    let mut previous: Option<&FieldName> = None;
    for binding in artifacts {
        if let Some(prior) = previous {
            match prior.cmp(&binding.name) {
                core::cmp::Ordering::Greater => return Err(ModuleManifestError::NonCanonicalOrder),
                core::cmp::Ordering::Equal => {
                    return Err(ModuleManifestError::DuplicateArtifact {
                        name: binding.name.to_string(),
                    })
                }
                core::cmp::Ordering::Less => {}
            }
        }
        previous = Some(&binding.name);
    }
    Ok(())
}

fn validate_ports(ports: &[PortDescriptor], inputs: bool) -> Result<(), ModuleManifestError> {
    let mut names = BTreeSet::new();
    let mut previous: Option<&FieldName> = None;
    for port in ports {
        port.value_type.validate()?;
        if let Some(prior) = previous {
            if prior > &port.name {
                return Err(ModuleManifestError::NonCanonicalOrder);
            }
        }
        previous = Some(&port.name);
        if !names.insert(port.name.as_str()) {
            return if inputs {
                Err(ModuleManifestError::DuplicateInput {
                    port: port.name.to_string(),
                })
            } else {
                Err(ModuleManifestError::DuplicateOutput {
                    port: port.name.to_string(),
                })
            };
        }
    }
    Ok(())
}

fn validate_requirements(
    requirements: &[CapabilityRequirement],
) -> Result<(), ModuleManifestError> {
    let mut previous: Option<&FieldName> = None;
    for requirement in requirements {
        if let Some(prior) = previous {
            match prior.cmp(&requirement.slot) {
                core::cmp::Ordering::Greater => return Err(ModuleManifestError::NonCanonicalOrder),
                core::cmp::Ordering::Equal => {
                    return Err(ModuleManifestError::DuplicateRequirementSlot {
                        slot: requirement.slot.to_string(),
                    })
                }
                core::cmp::Ordering::Less => {}
            }
        }
        previous = Some(&requirement.slot);
    }
    Ok(())
}

fn validate_state_slots(slots: &[StateSlot]) -> Result<(), ModuleManifestError> {
    let mut previous: Option<&FieldName> = None;
    for slot in slots {
        if let Some(prior) = previous {
            match prior.cmp(&slot.name) {
                core::cmp::Ordering::Greater => return Err(ModuleManifestError::NonCanonicalOrder),
                core::cmp::Ordering::Equal => {
                    return Err(ModuleManifestError::DuplicateStateSlot {
                        slot: slot.name.to_string(),
                    })
                }
                core::cmp::Ordering::Less => {}
            }
        }
        previous = Some(&slot.name);
    }
    Ok(())
}

fn validate_unique_sorted<T, F, E>(
    values: &[T],
    display: F,
    duplicate: E,
) -> Result<(), ModuleManifestError>
where
    T: Ord,
    F: Fn(&T) -> String,
    E: Fn(String) -> ModuleManifestError,
{
    for pair in values.windows(2) {
        match pair[0].cmp(&pair[1]) {
            core::cmp::Ordering::Greater => return Err(ModuleManifestError::NonCanonicalOrder),
            core::cmp::Ordering::Equal => return Err(duplicate(display(&pair[0]))),
            core::cmp::Ordering::Less => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{
        ArtifactBinding, CapabilityRequirement, ModuleManifest, ModuleManifestError,
        PortDescriptor, StateSlot,
    };
    use crate::artifact::{ArtifactRef, Sha256Digest};
    use crate::descriptors::StateOwnershipDescriptor;
    use crate::identity::{CapabilityId, ModuleId, SemanticVersion, StateId, VersionedRef};
    use crate::types::{FieldName, ValueType};

    fn artifact_binding(name: &str, bytes: &[u8]) -> ArtifactBinding {
        ArtifactBinding::new(
            FieldName::new(name).expect("valid artifact name"),
            ArtifactRef::new(Sha256Digest::of_bytes(bytes), bytes.len() as u64),
        )
    }

    #[test]
    fn manifest_canonicalizes_artifact_and_port_order() {
        let manifest = ModuleManifest::new(
            ModuleId::new("example.echo").expect("valid module id"),
            SemanticVersion::new(1, 0, 0),
            vec![
                artifact_binding("weights", b"weights"),
                artifact_binding("implementation", b"code"),
            ],
            vec![
                PortDescriptor::new(FieldName::new("z").expect("valid field"), ValueType::Text)
                    .expect("valid port"),
                PortDescriptor::new(FieldName::new("a").expect("valid field"), ValueType::Text)
                    .expect("valid port"),
            ],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .expect("valid manifest");
        assert_eq!(manifest.artifacts()[0].name().as_str(), "implementation");
        assert_eq!(manifest.inputs()[0].name().as_str(), "a");
    }

    #[test]
    fn requirement_slots_allow_same_capability_twice() {
        let capability = VersionedRef::new(
            CapabilityId::new("storage.key_value").expect("valid capability"),
            SemanticVersion::new(1, 0, 0),
        );
        let manifest = ModuleManifest::new(
            ModuleId::new("example.replication").expect("valid module id"),
            SemanticVersion::new(1, 0, 0),
            vec![artifact_binding("implementation", b"code")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![
                CapabilityRequirement::new(
                    FieldName::new("primary").expect("slot"),
                    capability.clone(),
                ),
                CapabilityRequirement::new(FieldName::new("secondary").expect("slot"), capability),
            ],
            Vec::new(),
            Vec::new(),
        )
        .expect("valid manifest");
        assert_eq!(manifest.requires().len(), 2);
    }

    #[test]
    fn state_slots_are_instance_scoped_and_named() {
        let state = VersionedRef::new(
            StateId::new("queue.buffer").expect("state id"),
            SemanticVersion::new(1, 0, 0),
        );
        let manifest = ModuleManifest::new(
            ModuleId::new("example.dual_queue").expect("module id"),
            SemanticVersion::new(1, 0, 0),
            vec![artifact_binding("implementation", b"code")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            vec![
                StateSlot::new(
                    FieldName::new("primary").expect("slot"),
                    StateOwnershipDescriptor::exclusive(state.clone()),
                ),
                StateSlot::new(
                    FieldName::new("secondary").expect("slot"),
                    StateOwnershipDescriptor::exclusive(state),
                ),
            ],
        )
        .expect("valid manifest");
        assert_eq!(manifest.state_slots().len(), 2);
    }

    #[test]
    fn manifest_rejects_duplicate_ports() {
        let result = ModuleManifest::new(
            ModuleId::new("example.echo").expect("valid module id"),
            SemanticVersion::new(1, 0, 0),
            vec![artifact_binding("implementation", b"code")],
            vec![
                PortDescriptor::new(
                    FieldName::new("input").expect("valid field"),
                    ValueType::Text,
                )
                .expect("valid port"),
                PortDescriptor::new(
                    FieldName::new("input").expect("valid field"),
                    ValueType::Text,
                )
                .expect("valid port"),
            ],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        );
        assert_eq!(
            result,
            Err(ModuleManifestError::DuplicateInput {
                port: "input".to_owned()
            })
        );
    }

    #[test]
    fn manifest_digest_round_trips_stably() {
        let manifest = ModuleManifest::new(
            ModuleId::new("example.echo").expect("valid module id"),
            SemanticVersion::new(1, 0, 0),
            vec![artifact_binding("implementation", b"code")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .expect("valid manifest");
        let bytes = manifest.to_canonical_bytes().expect("encode manifest");
        let decoded = ModuleManifest::from_canonical_bytes(&bytes).expect("decode manifest");
        assert_eq!(manifest, decoded);
        assert_eq!(manifest.key().expect("key"), decoded.key().expect("key"));
    }

    #[test]
    fn canonical_decoder_rejects_alternate_json_encoding() {
        let manifest = ModuleManifest::new(
            ModuleId::new("example.echo").expect("valid module id"),
            SemanticVersion::new(1, 0, 0),
            vec![artifact_binding("implementation", b"code")],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .expect("valid manifest");
        let canonical = manifest.to_canonical_bytes().expect("canonical bytes");
        let mut padded = Vec::with_capacity(canonical.len() + 1);
        padded.push(b' ');
        padded.extend_from_slice(&canonical);
        assert!(matches!(
            ModuleManifest::from_canonical_bytes(&padded),
            Err(crate::system_wire::SystemWireError::NonCanonicalEncoding)
        ));
    }
}
