use core::fmt;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

use crate::identity::TypeRef;

const MAX_TYPE_DEPTH: usize = 32;
const MAX_SEQUENCE_ITEMS: usize = 1024;
const MAX_FIELD_NAME_BYTES: usize = 64;

/// Error returned when a field name or structural value type is invalid.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TypeError {
    EmptyFieldName,
    FieldNameTooLong,
    InvalidFieldNameStart { field: String },
    InvalidFieldNameCharacter { field: String, character: char },
    TypeNestingTooDeep,
    TooManyItems,
    DuplicateRecordField { field: String },
}

impl fmt::Display for TypeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyFieldName => formatter.write_str("field name is empty"),
            Self::FieldNameTooLong => formatter.write_str("field name exceeds 64 bytes"),
            Self::InvalidFieldNameStart { field } => {
                write!(
                    formatter,
                    "field '{field}' must start with a lowercase ASCII letter"
                )
            }
            Self::InvalidFieldNameCharacter { field, character } => {
                write!(
                    formatter,
                    "field '{field}' contains invalid character '{character}'"
                )
            }
            Self::TypeNestingTooDeep => {
                formatter.write_str("value type nesting exceeds the R1 limit")
            }
            Self::TooManyItems => {
                formatter.write_str("value type contains too many tuple/record items")
            }
            Self::DuplicateRecordField { field } => {
                write!(formatter, "duplicate record field '{field}'")
            }
        }
    }
}

impl std::error::Error for TypeError {}

/// Canonical field/parameter name used inside typed interfaces.
#[derive(Clone, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct FieldName(String);

impl FieldName {
    /// Creates a canonical field name.
    ///
    /// Field names start with lowercase ASCII `a-z`; remaining characters may be `a-z`, `0-9`, or `_`.
    ///
    /// # Errors
    /// Returns [`TypeError`] when the field name is empty, too long, or non-canonical.
    pub fn new(value: impl Into<String>) -> Result<Self, TypeError> {
        let value = value.into();
        validate_field_name(&value)?;
        Ok(Self(value))
    }

    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for FieldName {
    type Error = TypeError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        Self::new(value)
    }
}

impl From<FieldName> for String {
    fn from(value: FieldName) -> Self {
        value.0
    }
}

impl fmt::Display for FieldName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

fn validate_field_name(value: &str) -> Result<(), TypeError> {
    if value.is_empty() {
        return Err(TypeError::EmptyFieldName);
    }
    if value.len() > MAX_FIELD_NAME_BYTES {
        return Err(TypeError::FieldNameTooLong);
    }

    let mut characters = value.chars();
    let first = characters.next().ok_or(TypeError::EmptyFieldName)?;
    if !first.is_ascii_lowercase() {
        return Err(TypeError::InvalidFieldNameStart {
            field: value.to_owned(),
        });
    }
    for character in characters {
        if !(character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_') {
            return Err(TypeError::InvalidFieldNameCharacter {
                field: value.to_owned(),
                character,
            });
        }
    }

    Ok(())
}

/// Named member of a structural record type.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RecordField {
    name: FieldName,
    value_type: ValueType,
}

impl RecordField {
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

/// Structural value type shared by contracts, state, and later System IR ports.
///
/// R1 intentionally starts with a compact set. Domain-specific tensor/audio/model
/// semantics belong in later dialects rather than in this universal enum.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValueType {
    Unit,
    Bool,
    I64,
    U64,
    F64,
    Bytes,
    Text,
    List(Box<Self>),
    Option(Box<Self>),
    Result { ok: Box<Self>, err: Box<Self> },
    Map { key: Box<Self>, value: Box<Self> },
    Tuple(Vec<Self>),
    Record(Vec<RecordField>),
    Named(TypeRef),
}

impl ValueType {
    /// Validates nesting and record invariants.
    ///
    /// # Errors
    /// Returns [`TypeError`] when nesting/collection limits are exceeded or a record
    /// contains duplicate field names.
    pub fn validate(&self) -> Result<(), TypeError> {
        self.validate_at_depth(0)
    }

    fn validate_at_depth(&self, depth: usize) -> Result<(), TypeError> {
        if depth > MAX_TYPE_DEPTH {
            return Err(TypeError::TypeNestingTooDeep);
        }

        match self {
            Self::List(inner) | Self::Option(inner) => inner.validate_at_depth(depth + 1),
            Self::Result { ok, err } => {
                ok.validate_at_depth(depth + 1)?;
                err.validate_at_depth(depth + 1)
            }
            Self::Map { key, value } => {
                key.validate_at_depth(depth + 1)?;
                value.validate_at_depth(depth + 1)
            }
            Self::Tuple(items) => {
                if items.len() > MAX_SEQUENCE_ITEMS {
                    return Err(TypeError::TooManyItems);
                }
                for item in items {
                    item.validate_at_depth(depth + 1)?;
                }
                Ok(())
            }
            Self::Record(fields) => {
                if fields.len() > MAX_SEQUENCE_ITEMS {
                    return Err(TypeError::TooManyItems);
                }
                let mut names = BTreeSet::new();
                for field in fields {
                    if !names.insert(field.name.as_str()) {
                        return Err(TypeError::DuplicateRecordField {
                            field: field.name.as_str().to_owned(),
                        });
                    }
                    field.value_type.validate_at_depth(depth + 1)?;
                }
                Ok(())
            }
            Self::Unit
            | Self::Bool
            | Self::I64
            | Self::U64
            | Self::F64
            | Self::Bytes
            | Self::Text
            | Self::Named(_) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{FieldName, RecordField, TypeError, ValueType};

    #[test]
    fn record_rejects_duplicate_fields() {
        let field = FieldName::new("value").expect("valid field name");
        let record = ValueType::Record(vec![
            RecordField::new(field.clone(), ValueType::U64),
            RecordField::new(field, ValueType::Text),
        ]);
        assert_eq!(
            record.validate(),
            Err(TypeError::DuplicateRecordField {
                field: "value".to_owned()
            })
        );
    }

    #[test]
    fn nested_structural_types_validate() {
        let payload = ValueType::Record(vec![RecordField::new(
            FieldName::new("items").expect("valid field name"),
            ValueType::List(Box::new(ValueType::Result {
                ok: Box::new(ValueType::Text),
                err: Box::new(ValueType::Bytes),
            })),
        )]);
        assert_eq!(payload.validate(), Ok(()));
    }

    #[test]
    fn field_names_are_deliberately_stricter_than_display_names() {
        assert!(FieldName::new("audio_chunk_2").is_ok());
        assert!(FieldName::new("AudioChunk").is_err());
        assert!(FieldName::new("audio-chunk").is_err());
        assert!(FieldName::new("2audio").is_err());
        assert!(FieldName::new("_audio").is_err());
    }
}
