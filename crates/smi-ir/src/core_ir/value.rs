use serde::{Deserialize, Serialize};

use crate::types::{FieldName, RecordField, ValueType};

const MAX_VALUE_ITEMS: usize = 4096;
const MAX_VALUE_DEPTH: usize = 32;

/// Deterministic runtime value representation used by Core IR and the reference runtime.
///
/// Floating-point values store raw IEEE-754 bits so equality and replay remain bit-exact,
/// including NaN payloads and signed zero.
#[derive(Clone, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RuntimeValue {
    Unit,
    Bool(bool),
    I64(i64),
    U64(u64),
    F64Bits(u64),
    Bytes(Vec<u8>),
    Text(String),
    List(Vec<Self>),
    Option(Option<Box<Self>>),
    ResultOk(Box<Self>),
    ResultErr(Box<Self>),
    Map(Vec<(Self, Self)>),
    Tuple(Vec<Self>),
    Record(Vec<(FieldName, Self)>),
}

impl RuntimeValue {
    #[must_use]
    pub fn from_f64(value: f64) -> Self {
        Self::F64Bits(value.to_bits())
    }

    #[must_use]
    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::F64Bits(bits) => Some(f64::from_bits(*bits)),
            _ => None,
        }
    }

    /// Returns the structural type when it is representable without a dialect-specific type.
    #[must_use]
    pub fn structural_type(&self) -> Option<ValueType> {
        match self {
            Self::Unit => Some(ValueType::Unit),
            Self::Bool(_) => Some(ValueType::Bool),
            Self::I64(_) => Some(ValueType::I64),
            Self::U64(_) => Some(ValueType::U64),
            Self::F64Bits(_) => Some(ValueType::F64),
            Self::Bytes(_) => Some(ValueType::Bytes),
            Self::Text(_) => Some(ValueType::Text),
            Self::List(items) => {
                common_list_type(items).map(|value| ValueType::List(Box::new(value)))
            }
            Self::Option(None) | Self::ResultOk(_) | Self::ResultErr(_) => None,
            Self::Option(Some(value)) => value
                .structural_type()
                .map(|inner| ValueType::Option(Box::new(inner))),
            Self::Map(entries) => common_map_type(entries),
            Self::Tuple(items) => items
                .iter()
                .map(Self::structural_type)
                .collect::<Option<Vec<_>>>()
                .map(ValueType::Tuple),
            Self::Record(fields) => fields
                .iter()
                .map(|(name, value)| {
                    value
                        .structural_type()
                        .map(|value_type| RecordField::new(name.clone(), value_type))
                })
                .collect::<Option<Vec<_>>>()
                .map(ValueType::Record),
        }
    }

    /// Checks a value against an exact structural type.
    ///
    /// Named/dialect types deliberately return `false`; they must lower to Core-compatible
    /// structural values before reaching the reference runtime.
    #[must_use]
    pub fn matches_type(&self, expected: &ValueType) -> bool {
        self.matches_type_at_depth(expected, 0)
    }

    fn matches_type_at_depth(&self, expected: &ValueType, depth: usize) -> bool {
        if depth > MAX_VALUE_DEPTH {
            return false;
        }
        match (self, expected) {
            (Self::Unit, ValueType::Unit)
            | (Self::Bool(_), ValueType::Bool)
            | (Self::I64(_), ValueType::I64)
            | (Self::U64(_), ValueType::U64)
            | (Self::F64Bits(_), ValueType::F64)
            | (Self::Bytes(_), ValueType::Bytes)
            | (Self::Text(_), ValueType::Text)
            | (Self::Option(None), ValueType::Option(_)) => true,
            (Self::List(items), ValueType::List(inner)) => {
                items.len() <= MAX_VALUE_ITEMS
                    && items
                        .iter()
                        .all(|item| item.matches_type_at_depth(inner, depth + 1))
            }
            (Self::Option(Some(value)), ValueType::Option(inner)) => {
                value.matches_type_at_depth(inner, depth + 1)
            }
            (Self::ResultOk(value), ValueType::Result { ok, .. }) => {
                value.matches_type_at_depth(ok, depth + 1)
            }
            (Self::ResultErr(value), ValueType::Result { err, .. }) => {
                value.matches_type_at_depth(err, depth + 1)
            }
            (Self::Map(entries), ValueType::Map { key, value }) => {
                entries.len() <= MAX_VALUE_ITEMS
                    && strictly_sorted_map(entries)
                    && entries.iter().all(|(entry_key, entry_value)| {
                        entry_key.matches_type_at_depth(key, depth + 1)
                            && entry_value.matches_type_at_depth(value, depth + 1)
                    })
            }
            (Self::Tuple(items), ValueType::Tuple(expected_items)) => {
                items.len() == expected_items.len()
                    && items
                        .iter()
                        .zip(expected_items)
                        .all(|(item, expected_item)| {
                            item.matches_type_at_depth(expected_item, depth + 1)
                        })
            }
            (Self::Record(fields), ValueType::Record(expected_fields)) => {
                fields.len() == expected_fields.len()
                    && fields
                        .iter()
                        .zip(expected_fields)
                        .all(|((name, value), expected_field)| {
                            name == expected_field.name()
                                && value
                                    .matches_type_at_depth(expected_field.value_type(), depth + 1)
                        })
            }
            _ => false,
        }
    }
}

fn common_list_type(items: &[RuntimeValue]) -> Option<ValueType> {
    let first = items.first()?.structural_type()?;
    if items
        .iter()
        .skip(1)
        .all(|item| item.structural_type().as_ref() == Some(&first))
    {
        Some(first)
    } else {
        None
    }
}

fn common_map_type(entries: &[(RuntimeValue, RuntimeValue)]) -> Option<ValueType> {
    if entries.is_empty() || !strictly_sorted_map(entries) {
        return None;
    }
    let key_type = entries.first()?.0.structural_type()?;
    let value_type = entries.first()?.1.structural_type()?;
    if entries.iter().all(|(key, value)| {
        key.structural_type().as_ref() == Some(&key_type)
            && value.structural_type().as_ref() == Some(&value_type)
    }) {
        Some(ValueType::Map {
            key: Box::new(key_type),
            value: Box::new(value_type),
        })
    } else {
        None
    }
}

fn strictly_sorted_map(entries: &[(RuntimeValue, RuntimeValue)]) -> bool {
    entries.windows(2).all(|window| window[0].0 < window[1].0)
}
