use core::fmt;

use serde::{Deserialize, Serialize};

use crate::descriptors::{DescriptorError, SemanticObject};

/// Canonical semantic-document schema version.
pub const WIRE_SCHEMA_VERSION: u16 = 1;
const MAX_DOCUMENT_BYTES: usize = 1024 * 1024;

/// Error produced by canonical semantic serialization/deserialization.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Error {
    DocumentTooLarge,
    InvalidJson(String),
    UnsupportedSchema(u16),
    InvalidDescriptor(DescriptorError),
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DocumentTooLarge => {
                formatter.write_str("semantic document exceeds the R1 size limit")
            }
            Self::InvalidJson(error) => write!(formatter, "invalid semantic JSON: {error}"),
            Self::UnsupportedSchema(version) => {
                write!(formatter, "unsupported wire schema version {version}")
            }
            Self::InvalidDescriptor(error) => {
                write!(formatter, "invalid semantic descriptor: {error}")
            }
        }
    }
}

impl std::error::Error for Error {}

impl From<DescriptorError> for Error {
    fn from(value: DescriptorError) -> Self {
        Self::InvalidDescriptor(value)
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema: u16,
    object: SemanticObject,
}

impl SemanticObject {
    /// Serializes this object into canonical compact JSON wrapped by an explicit schema version.
    ///
    /// Determinism depends on the semantic core using ordered structs/vectors and prohibiting
    /// unordered map types. Golden tests freeze the exact R1 representation.
    ///
    /// # Errors
    /// Returns [`Error`] when the descriptor is invalid, serialization fails, or the encoded
    /// document exceeds the R1 size limit.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, Error> {
        self.validate()?;
        let bytes = serde_json::to_vec(&Envelope {
            schema: WIRE_SCHEMA_VERSION,
            object: self.clone(),
        })
        .map_err(|error| Error::InvalidJson(error.to_string()))?;
        if bytes.len() > MAX_DOCUMENT_BYTES {
            return Err(Error::DocumentTooLarge);
        }
        Ok(bytes)
    }

    /// Parses one complete canonical R1 semantic object.
    ///
    /// JSON syntax is accepted only when it conforms to the explicit schema and all semantic
    /// validation rules. Unknown struct fields and non-canonical identifiers are rejected.
    ///
    /// # Errors
    /// Returns [`Error`] for oversized, invalid, unsupported, or semantically invalid input.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, Error> {
        if bytes.len() > MAX_DOCUMENT_BYTES {
            return Err(Error::DocumentTooLarge);
        }
        let envelope: Envelope =
            serde_json::from_slice(bytes).map_err(|error| Error::InvalidJson(error.to_string()))?;
        if envelope.schema != WIRE_SCHEMA_VERSION {
            return Err(Error::UnsupportedSchema(envelope.schema));
        }
        envelope.object.validate()?;
        Ok(envelope.object)
    }
}

#[cfg(test)]
mod tests {
    use super::{Error, WIRE_SCHEMA_VERSION};
    use crate::descriptors::{
        CapabilityDescriptor, ContractDescriptor, ContractField, EffectDescriptor, SemanticObject,
        StateDescriptor, StateOwnershipDescriptor,
    };
    use crate::identity::{
        CapabilityId, ContractId, EffectId, SemanticVersion, StateId, TypeId, VersionedRef,
    };
    use crate::types::{FieldName, RecordField, ValueType};

    fn sample_contract(value_type: ValueType) -> ContractDescriptor {
        ContractDescriptor::new(
            ContractId::new("speech.generate").expect("valid contract id"),
            SemanticVersion::new(1, 2, 0),
            vec![ContractField::new(
                FieldName::new("input").expect("valid field"),
                value_type,
            )],
            vec![ContractField::new(
                FieldName::new("output").expect("valid field"),
                ValueType::Bytes,
            )],
        )
        .expect("valid contract")
    }

    fn generated_type(seed: u64, depth: u8) -> ValueType {
        if depth >= 4 {
            return match seed % 4 {
                0 => ValueType::Bool,
                1 => ValueType::U64,
                2 => ValueType::Text,
                _ => ValueType::Bytes,
            };
        }

        match seed % 9 {
            0 => ValueType::I64,
            1 => ValueType::F64,
            2 => ValueType::List(Box::new(generated_type(seed.rotate_left(7), depth + 1))),
            3 => ValueType::Option(Box::new(generated_type(seed.rotate_left(11), depth + 1))),
            4 => ValueType::Result {
                ok: Box::new(generated_type(seed.rotate_left(13), depth + 1)),
                err: Box::new(ValueType::Text),
            },
            5 => ValueType::Map {
                key: Box::new(ValueType::Text),
                value: Box::new(generated_type(seed.rotate_left(17), depth + 1)),
            },
            6 => ValueType::Tuple(vec![
                generated_type(seed.rotate_left(17), depth + 1),
                generated_type(seed.rotate_left(19), depth + 1),
            ]),
            7 => ValueType::Record(vec![RecordField::new(
                FieldName::new(format!("field_{depth}")).expect("generated field is valid"),
                generated_type(seed.rotate_left(23), depth + 1),
            )]),
            _ => ValueType::Named(VersionedRef::new(
                TypeId::new("tensor.value").expect("valid generated type id"),
                SemanticVersion::new(1, 0, 0),
            )),
        }
    }

    #[test]
    fn golden_contract_encoding_is_frozen() {
        let object = SemanticObject::Contract(
            ContractDescriptor::new(
                ContractId::new("math.add").expect("valid contract id"),
                SemanticVersion::new(1, 0, 0),
                Vec::new(),
                Vec::new(),
            )
            .expect("valid contract"),
        );
        let bytes = object
            .to_canonical_bytes()
            .expect("encode canonical object");
        assert_eq!(
            bytes,
            br#"{"schema":1,"object":{"contract":{"id":"math.add","version":{"major":1,"minor":0,"patch":0},"inputs":[],"outputs":[]}}}"#
        );
        assert_eq!(WIRE_SCHEMA_VERSION, 1);
    }

    #[test]
    fn all_semantic_object_kinds_round_trip() {
        let contract = sample_contract(ValueType::Text);
        let contract_ref = contract.reference();
        let state = StateDescriptor::new(
            StateId::new("session.voice").expect("valid state id"),
            SemanticVersion::new(2, 0, 1),
            ValueType::Bytes,
        )
        .expect("valid state");

        let objects = vec![
            SemanticObject::Contract(contract),
            SemanticObject::Capability(CapabilityDescriptor::new(
                CapabilityId::new("speech.generate").expect("valid capability id"),
                SemanticVersion::new(3, 0, 0),
                contract_ref.clone(),
            )),
            SemanticObject::Effect(EffectDescriptor::new(
                EffectId::new("audio.output").expect("valid effect id"),
                SemanticVersion::new(1, 1, 0),
                contract_ref,
            )),
            SemanticObject::State(state.clone()),
            SemanticObject::StateOwnership(StateOwnershipDescriptor::exclusive(state.reference())),
        ];

        for object in objects {
            let first = object.to_canonical_bytes().expect("first encoding");
            let second = object.to_canonical_bytes().expect("second encoding");
            assert_eq!(first, second, "canonical bytes must be deterministic");
            assert_eq!(SemanticObject::from_canonical_bytes(&first), Ok(object));
        }
    }

    #[test]
    fn generated_nested_types_round_trip() {
        for seed in 0..256_u64 {
            let object = SemanticObject::Contract(sample_contract(generated_type(seed, 0)));
            let bytes = object
                .to_canonical_bytes()
                .expect("encode generated object");
            assert_eq!(SemanticObject::from_canonical_bytes(&bytes), Ok(object));
        }
    }

    #[test]
    fn decoder_rejects_unsupported_schema_and_trailing_data() {
        let unsupported = br#"{"schema":2,"object":{"contract":{"id":"math.add","version":{"major":1,"minor":0,"patch":0},"inputs":[],"outputs":[]}}}"#;
        assert_eq!(
            SemanticObject::from_canonical_bytes(unsupported),
            Err(Error::UnsupportedSchema(2))
        );

        let trailing = br#"{"schema":1,"object":{"contract":{"id":"math.add","version":{"major":1,"minor":0,"patch":0},"inputs":[],"outputs":[]}}}x"#;
        assert!(matches!(
            SemanticObject::from_canonical_bytes(trailing),
            Err(Error::InvalidJson(_))
        ));
    }

    #[test]
    fn decoder_rejects_noncanonical_identity() {
        let invalid = br#"{"schema":1,"object":{"contract":{"id":"Math.add","version":{"major":1,"minor":0,"patch":0},"inputs":[],"outputs":[]}}}"#;
        assert!(matches!(
            SemanticObject::from_canonical_bytes(invalid),
            Err(Error::InvalidJson(_))
        ));
    }
}
