use core::fmt;
use std::collections::BTreeMap;

use crate::descriptors::{
    CapabilityDescriptor, ContractDescriptor, EffectDescriptor, StateDescriptor,
};
use crate::identity::{CapabilityRef, ContractRef, EffectRef, ModuleRef, StateRef};
use crate::module_manifest::{ModuleKey, ModuleManifest};
use crate::system_wire::SystemWireError;

/// Result of adding an immutable definition version to the registry.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegisterOutcome {
    Registered,
    AlreadyRegistered,
}

/// Error returned when immutable registry identity is violated.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RegistryError {
    ManifestWire(SystemWireError),
    InvalidDefinition {
        kind: &'static str,
        error: String,
    },
    VersionCollision {
        kind: &'static str,
        definition: String,
    },
}

impl fmt::Display for RegistryError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ManifestWire(error) => write!(formatter, "cannot identify module manifest: {error}"),
            Self::InvalidDefinition { kind, error } => {
                write!(formatter, "invalid {kind} definition: {error}")
            }
            Self::VersionCollision { kind, definition } => write!(
                formatter,
                "{kind} version '{definition}' is already registered with different immutable content"
            ),
        }
    }
}

impl std::error::Error for RegistryError {}

impl From<SystemWireError> for RegistryError {
    fn from(value: SystemWireError) -> Self {
        Self::ManifestWire(value)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
struct RegisteredModule {
    key: ModuleKey,
    manifest: ModuleManifest,
}

/// Canonical catalog of immutable definitions available to System IR and later verification.
///
/// This is one definition authority, not a graph or runtime state owner. Semantic versions are
/// immutable: identical re-registration is idempotent, while reusing a version for different
/// content is rejected. Module manifests additionally carry a content digest in [`ModuleKey`].
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct DefinitionRegistry {
    contracts: BTreeMap<ContractRef, ContractDescriptor>,
    capabilities: BTreeMap<CapabilityRef, CapabilityDescriptor>,
    effects: BTreeMap<EffectRef, EffectDescriptor>,
    states: BTreeMap<StateRef, StateDescriptor>,
    modules: BTreeMap<ModuleRef, RegisteredModule>,
}

impl DefinitionRegistry {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            contracts: BTreeMap::new(),
            capabilities: BTreeMap::new(),
            effects: BTreeMap::new(),
            states: BTreeMap::new(),
            modules: BTreeMap::new(),
        }
    }

    /// Registers one immutable contract definition.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the same version already exists with different content.
    pub fn register_contract(
        &mut self,
        descriptor: ContractDescriptor,
    ) -> Result<RegisterOutcome, RegistryError> {
        descriptor
            .validate()
            .map_err(|error| RegistryError::InvalidDefinition {
                kind: "contract",
                error: error.to_string(),
            })?;
        let key = descriptor.reference();
        register_immutable(&mut self.contracts, key, descriptor, "contract")
    }

    /// Registers one immutable capability definition.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the same version already exists with different content.
    pub fn register_capability(
        &mut self,
        descriptor: CapabilityDescriptor,
    ) -> Result<RegisterOutcome, RegistryError> {
        let key = descriptor.reference();
        register_immutable(&mut self.capabilities, key, descriptor, "capability")
    }

    /// Registers one immutable effect definition.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the same version already exists with different content.
    pub fn register_effect(
        &mut self,
        descriptor: EffectDescriptor,
    ) -> Result<RegisterOutcome, RegistryError> {
        let key = descriptor.reference();
        register_immutable(&mut self.effects, key, descriptor, "effect")
    }

    /// Registers one immutable state definition.
    ///
    /// # Errors
    /// Returns [`RegistryError`] if the same version already exists with different content.
    pub fn register_state(
        &mut self,
        descriptor: StateDescriptor,
    ) -> Result<RegisterOutcome, RegistryError> {
        descriptor
            .validate()
            .map_err(|error| RegistryError::InvalidDefinition {
                kind: "state",
                error: error.to_string(),
            })?;
        let key = descriptor.reference();
        register_immutable(&mut self.states, key, descriptor, "state")
    }

    /// Registers one immutable module manifest version.
    ///
    /// # Errors
    /// Returns [`RegistryError`] when manifest identity cannot be computed or when the same
    /// semantic module version is reused for different content.
    pub fn register_module(
        &mut self,
        manifest: ModuleManifest,
    ) -> Result<RegisterOutcome, RegistryError> {
        let key = manifest.key()?;
        let reference = manifest.reference();
        if let Some(existing) = self.modules.get(&reference) {
            if existing.key == key && existing.manifest == manifest {
                return Ok(RegisterOutcome::AlreadyRegistered);
            }
            return Err(RegistryError::VersionCollision {
                kind: "module",
                definition: reference.to_string(),
            });
        }
        self.modules
            .insert(reference, RegisteredModule { key, manifest });
        Ok(RegisterOutcome::Registered)
    }

    #[must_use]
    pub fn contract(&self, reference: &ContractRef) -> Option<&ContractDescriptor> {
        self.contracts.get(reference)
    }

    #[must_use]
    pub fn capability(&self, reference: &CapabilityRef) -> Option<&CapabilityDescriptor> {
        self.capabilities.get(reference)
    }

    #[must_use]
    pub fn effect(&self, reference: &EffectRef) -> Option<&EffectDescriptor> {
        self.effects.get(reference)
    }

    #[must_use]
    pub fn state(&self, reference: &StateRef) -> Option<&StateDescriptor> {
        self.states.get(reference)
    }

    #[must_use]
    pub fn module(&self, reference: &ModuleRef) -> Option<&ModuleManifest> {
        self.modules.get(reference).map(|entry| &entry.manifest)
    }

    #[must_use]
    pub fn module_key(&self, reference: &ModuleRef) -> Option<&ModuleKey> {
        self.modules.get(reference).map(|entry| &entry.key)
    }

    /// Resolves an exact module key only when both semantic version and manifest digest match.
    #[must_use]
    pub fn resolve_module(&self, key: &ModuleKey) -> Option<&ModuleManifest> {
        self.modules
            .get(key.module())
            .filter(|entry| entry.key == *key)
            .map(|entry| &entry.manifest)
    }

    #[must_use]
    pub fn module_count(&self) -> usize {
        self.modules.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.contracts.is_empty()
            && self.capabilities.is_empty()
            && self.effects.is_empty()
            && self.states.is_empty()
            && self.modules.is_empty()
    }

    /// Iterates contract definitions in canonical semantic-reference order.
    pub fn contracts(&self) -> impl Iterator<Item = (&ContractRef, &ContractDescriptor)> {
        self.contracts.iter()
    }

    /// Iterates capability definitions in canonical semantic-reference order.
    pub fn capabilities(&self) -> impl Iterator<Item = (&CapabilityRef, &CapabilityDescriptor)> {
        self.capabilities.iter()
    }

    /// Iterates effect definitions in canonical semantic-reference order.
    pub fn effects(&self) -> impl Iterator<Item = (&EffectRef, &EffectDescriptor)> {
        self.effects.iter()
    }

    /// Iterates state definitions in canonical semantic-reference order.
    pub fn states(&self) -> impl Iterator<Item = (&StateRef, &StateDescriptor)> {
        self.states.iter()
    }

    /// Iterates module definitions in canonical semantic-module-reference order.
    pub fn modules(&self) -> impl Iterator<Item = (&ModuleKey, &ModuleManifest)> {
        self.modules
            .values()
            .map(|entry| (&entry.key, &entry.manifest))
    }
}

fn register_immutable<K, V>(
    entries: &mut BTreeMap<K, V>,
    key: K,
    value: V,
    kind: &'static str,
) -> Result<RegisterOutcome, RegistryError>
where
    K: Ord + fmt::Display,
    V: Eq,
{
    if let Some(existing) = entries.get(&key) {
        if existing == &value {
            return Ok(RegisterOutcome::AlreadyRegistered);
        }
        return Err(RegistryError::VersionCollision {
            kind,
            definition: key.to_string(),
        });
    }
    entries.insert(key, value);
    Ok(RegisterOutcome::Registered)
}

#[cfg(test)]
mod tests {
    use super::{DefinitionRegistry, RegisterOutcome, RegistryError};
    use crate::artifact::{ArtifactRef, Sha256Digest};
    use crate::descriptors::{ContractDescriptor, ContractField};
    use crate::identity::{ContractId, ModuleId, SemanticVersion};
    use crate::module_manifest::{ArtifactBinding, ModuleManifest};
    use crate::types::{FieldName, ValueType};

    fn manifest(bytes: &[u8]) -> ModuleManifest {
        ModuleManifest::new(
            ModuleId::new("example.module").expect("valid module id"),
            SemanticVersion::new(1, 0, 0),
            vec![ArtifactBinding::new(
                FieldName::new("implementation").expect("valid artifact name"),
                ArtifactRef::new(Sha256Digest::of_bytes(bytes), bytes.len() as u64),
            )],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
            Vec::new(),
        )
        .expect("valid manifest")
    }

    #[test]
    fn identical_module_registration_is_idempotent() {
        let mut registry = DefinitionRegistry::new();
        let module = manifest(b"one");
        assert_eq!(
            registry.register_module(module.clone()),
            Ok(RegisterOutcome::Registered)
        );
        assert_eq!(
            registry.register_module(module),
            Ok(RegisterOutcome::AlreadyRegistered)
        );
        assert_eq!(registry.module_count(), 1);
    }

    #[test]
    fn module_version_cannot_be_reused_for_different_content() {
        let mut registry = DefinitionRegistry::new();
        registry
            .register_module(manifest(b"one"))
            .expect("initial registration");
        assert!(matches!(
            registry.register_module(manifest(b"two")),
            Err(RegistryError::VersionCollision { kind: "module", .. })
        ));
    }

    #[test]
    fn semantic_definitions_share_the_same_registry_authority() {
        let mut registry = DefinitionRegistry::new();
        let contract = ContractDescriptor::new(
            ContractId::new("example.echo").expect("contract id"),
            SemanticVersion::new(1, 0, 0),
            vec![ContractField::new(
                FieldName::new("input").expect("field"),
                ValueType::Text,
            )],
            Vec::new(),
        )
        .expect("valid contract");
        let reference = contract.reference();
        assert_eq!(
            registry.register_contract(contract.clone()),
            Ok(RegisterOutcome::Registered)
        );
        assert_eq!(registry.contract(&reference), Some(&contract));
        assert_eq!(
            registry.register_contract(contract),
            Ok(RegisterOutcome::AlreadyRegistered)
        );
    }
}
