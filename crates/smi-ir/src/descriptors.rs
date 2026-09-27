use core::fmt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::identity::{
    CapabilityId, ContractId, ContractRef, EffectId, SemanticVersion, StateId, StateRef,
};
use crate::types::{FieldName, TypeError, ValueType};

const MAX_CONTRACT_FIELDS: usize = 1024;

/// Error returned when a semantic descriptor violates its local invariants.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DescriptorError {
    TooManyContractFields,
    DuplicateInput { field: String },
    DuplicateOutput { field: String },
    InvalidType(TypeError),
}

impl fmt::Display for DescriptorError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyContractFields => {
                formatter.write_str("contract contains too many input/output fields")
            }
            Self::DuplicateInput { field } => {
                write!(formatter, "duplicate contract input '{field}'")
            }
            Self::DuplicateOutput { field } => {
                write!(formatter, "duplicate contract output '{field}'")
            }
            Self::InvalidType(error) => write!(formatter, "invalid structural type: {error}"),
        }
    }
}

impl std::error::Error for DescriptorError {}

impl From<TypeError> for DescriptorError {
    fn from(value: TypeError) -> Self {
        Self::InvalidType(value)
    }
}

/// Typed field on a contract boundary.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContractField {
    name: FieldName,
    value_type: ValueType,
}

impl ContractField {
    #[must_use]
    pub const fn new(name: FieldName, value_type: ValueType) -> Self {
        Self { name, value_type }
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

/// Versioned behavioral/structural interface.
///
/// Wave 1 gives contracts typed input/output structure. Higher-level behavioral
/// guarantees may later be expressed by dialect-specific verification without changing
/// this universal identity/boundary model.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct ContractDescriptor {
    id: ContractId,
    version: SemanticVersion,
    inputs: Vec<ContractField>,
    outputs: Vec<ContractField>,
}

impl ContractDescriptor {
    /// Creates and validates a contract descriptor.
    ///
    /// # Errors
    /// Returns [`DescriptorError`] for duplicate fields or invalid nested value types.
    pub fn new(
        id: ContractId,
        version: SemanticVersion,
        inputs: Vec<ContractField>,
        outputs: Vec<ContractField>,
    ) -> Result<Self, DescriptorError> {
        validate_contract_fields(&inputs, true)?;
        validate_contract_fields(&outputs, false)?;
        Ok(Self {
            id,
            version,
            inputs,
            outputs,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &ContractId {
        &self.id
    }

    #[must_use]
    pub const fn version(&self) -> SemanticVersion {
        self.version
    }

    #[must_use]
    pub fn reference(&self) -> ContractRef {
        ContractRef::new(self.id.clone(), self.version)
    }

    #[must_use]
    pub fn inputs(&self) -> &[ContractField] {
        &self.inputs
    }

    #[must_use]
    pub fn outputs(&self) -> &[ContractField] {
        &self.outputs
    }
}

fn validate_contract_fields(fields: &[ContractField], inputs: bool) -> Result<(), DescriptorError> {
    if fields.len() > MAX_CONTRACT_FIELDS {
        return Err(DescriptorError::TooManyContractFields);
    }
    let mut names = BTreeSet::new();
    for field in fields {
        if !names.insert(field.name.as_str()) {
            return if inputs {
                Err(DescriptorError::DuplicateInput {
                    field: field.name.as_str().to_owned(),
                })
            } else {
                Err(DescriptorError::DuplicateOutput {
                    field: field.name.as_str().to_owned(),
                })
            };
        }
        field.value_type.validate()?;
    }
    Ok(())
}

/// Provider-independent function bound to a versioned contract.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CapabilityDescriptor {
    id: CapabilityId,
    version: SemanticVersion,
    contract: ContractRef,
}

impl CapabilityDescriptor {
    #[must_use]
    pub const fn new(id: CapabilityId, version: SemanticVersion, contract: ContractRef) -> Self {
        Self {
            id,
            version,
            contract,
        }
    }

    #[must_use]
    pub const fn id(&self) -> &CapabilityId {
        &self.id
    }

    #[must_use]
    pub const fn version(&self) -> SemanticVersion {
        self.version
    }

    #[must_use]
    pub fn reference(&self) -> crate::identity::CapabilityRef {
        crate::identity::CapabilityRef::new(self.id.clone(), self.version)
    }

    #[must_use]
    pub const fn contract(&self) -> &ContractRef {
        &self.contract
    }
}

/// Explicit interaction with authority outside pure computation or owned state.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct EffectDescriptor {
    id: EffectId,
    version: SemanticVersion,
    contract: ContractRef,
}

impl EffectDescriptor {
    #[must_use]
    pub const fn new(id: EffectId, version: SemanticVersion, contract: ContractRef) -> Self {
        Self {
            id,
            version,
            contract,
        }
    }

    #[must_use]
    pub const fn id(&self) -> &EffectId {
        &self.id
    }

    #[must_use]
    pub const fn version(&self) -> SemanticVersion {
        self.version
    }

    #[must_use]
    pub fn reference(&self) -> crate::identity::EffectRef {
        crate::identity::EffectRef::new(self.id.clone(), self.version)
    }

    #[must_use]
    pub const fn contract(&self) -> &ContractRef {
        &self.contract
    }
}

/// Versioned mutable state definition and its structural value type.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StateDescriptor {
    id: StateId,
    version: SemanticVersion,
    value_type: ValueType,
}

impl StateDescriptor {
    /// Creates a validated state descriptor.
    ///
    /// # Errors
    /// Returns [`DescriptorError`] when the state value type is invalid.
    pub fn new(
        id: StateId,
        version: SemanticVersion,
        value_type: ValueType,
    ) -> Result<Self, DescriptorError> {
        value_type.validate()?;
        Ok(Self {
            id,
            version,
            value_type,
        })
    }

    #[must_use]
    pub const fn id(&self) -> &StateId {
        &self.id
    }

    #[must_use]
    pub const fn version(&self) -> SemanticVersion {
        self.version
    }

    #[must_use]
    pub fn reference(&self) -> StateRef {
        StateRef::new(self.id.clone(), self.version)
    }

    #[must_use]
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }
}

/// Exclusive ownership claim over a versioned state definition within an enclosing scope.
///
/// The claim deliberately does not encode global identity. Wave 2 places claims in named module
/// state slots, and each module instance provides the ownership scope. Shared state, if later
/// required, must use an explicit mechanism rather than accidental cross-instance aliasing.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(deny_unknown_fields)]
pub struct StateOwnershipDescriptor {
    state: StateRef,
}

impl StateOwnershipDescriptor {
    #[must_use]
    pub const fn exclusive(state: StateRef) -> Self {
        Self { state }
    }

    #[must_use]
    pub const fn state(&self) -> &StateRef {
        &self.state
    }
}

/// Any standalone semantic object that can be stored or transmitted canonically in Wave 1.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SemanticObject {
    Contract(ContractDescriptor),
    Capability(CapabilityDescriptor),
    Effect(EffectDescriptor),
    State(StateDescriptor),
    StateOwnership(StateOwnershipDescriptor),
}

impl ContractDescriptor {
    /// Re-validates this contract after deserialization or structural construction.
    ///
    /// # Errors
    /// Returns [`DescriptorError`] when field or type invariants are violated.
    pub fn validate(&self) -> Result<(), DescriptorError> {
        validate_contract_fields(&self.inputs, true)?;
        validate_contract_fields(&self.outputs, false)
    }
}

impl StateDescriptor {
    /// Re-validates the state value type.
    ///
    /// # Errors
    /// Returns [`DescriptorError`] when the structural value type is invalid.
    pub fn validate(&self) -> Result<(), DescriptorError> {
        self.value_type.validate().map_err(DescriptorError::from)
    }
}

impl SemanticObject {
    /// Re-validates local semantic invariants after decoding.
    ///
    /// # Errors
    /// Returns [`DescriptorError`] when a descriptor violates Wave 1 invariants.
    pub fn validate(&self) -> Result<(), DescriptorError> {
        match self {
            Self::Contract(value) => value.validate(),
            Self::State(value) => value.validate(),
            Self::Capability(_) | Self::Effect(_) | Self::StateOwnership(_) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ContractDescriptor, ContractField, DescriptorError, StateDescriptor};
    use crate::identity::{ContractId, SemanticVersion, StateId};
    use crate::types::{FieldName, ValueType};

    #[test]
    fn contract_rejects_duplicate_input_names() {
        let name = FieldName::new("value").expect("valid field name");
        let result = ContractDescriptor::new(
            ContractId::new("math.add").expect("valid contract id"),
            SemanticVersion::new(1, 0, 0),
            vec![
                ContractField::new(name.clone(), ValueType::I64),
                ContractField::new(name, ValueType::I64),
            ],
            Vec::new(),
        );
        assert_eq!(
            result,
            Err(DescriptorError::DuplicateInput {
                field: "value".to_owned()
            })
        );
    }

    #[test]
    fn state_descriptor_carries_explicit_value_type() {
        let state = StateDescriptor::new(
            StateId::new("session.counter").expect("valid state id"),
            SemanticVersion::new(1, 0, 0),
            ValueType::U64,
        )
        .expect("valid state descriptor");
        assert_eq!(state.value_type(), &ValueType::U64);
        assert_eq!(state.reference().to_string(), "session.counter@1.0.0");
    }
}
