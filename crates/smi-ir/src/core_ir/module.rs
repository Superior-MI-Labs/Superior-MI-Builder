use core::fmt;
use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::identity::EffectRef;
use crate::system_wire::{decode_document, encode_document, ensure_canonical, SystemWireError};
use crate::types::{FieldName, ValueType};

use super::value::RuntimeValue;

const CORE_MODULE_DOCUMENT_KIND: &str = "core_module";
const CORE_MODULE_DOCUMENT_SCHEMA: u16 = 2;
const MAX_CORE_PORTS: usize = 4096;
const MAX_CORE_OPERATIONS: usize = 65_536;

/// SSA value identity local to one Core module.
#[derive(Clone, Copy, Debug, Deserialize, Eq, Hash, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(transparent)]
pub struct CoreValueId(u32);

impl CoreValueId {
    #[must_use]
    pub const fn new(value: u32) -> Self {
        Self(value)
    }

    #[must_use]
    pub const fn get(self) -> u32 {
        self.0
    }
}

impl fmt::Display for CoreValueId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "%{}", self.0)
    }
}

/// Typed Core module input parameter.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreInput {
    name: FieldName,
    value: CoreValueId,
    value_type: ValueType,
}

impl CoreInput {
    #[must_use]
    pub const fn new(name: FieldName, value: CoreValueId, value_type: ValueType) -> Self {
        Self {
            name,
            value,
            value_type,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &FieldName {
        &self.name
    }

    #[must_use]
    pub const fn value(&self) -> CoreValueId {
        self.value
    }

    #[must_use]
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }
}

/// Typed Core module output bound to one SSA value.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreOutput {
    name: FieldName,
    value: CoreValueId,
    value_type: ValueType,
}

impl CoreOutput {
    #[must_use]
    pub const fn new(name: FieldName, value: CoreValueId, value_type: ValueType) -> Self {
        Self {
            name,
            value,
            value_type,
        }
    }

    #[must_use]
    pub const fn name(&self) -> &FieldName {
        &self.name
    }

    #[must_use]
    pub const fn value(&self) -> CoreValueId {
        self.value
    }

    #[must_use]
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }
}

/// Typed result identity produced by an external effect call.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreEffectResult {
    value: CoreValueId,
    value_type: ValueType,
}

impl CoreEffectResult {
    #[must_use]
    pub const fn new(value: CoreValueId, value_type: ValueType) -> Self {
        Self { value, value_type }
    }

    #[must_use]
    pub const fn value(&self) -> CoreValueId {
        self.value
    }

    #[must_use]
    pub const fn value_type(&self) -> &ValueType {
        &self.value_type
    }
}

/// Minimal executable Core operations for the R1 reference path.
///
/// This is intentionally not a universal standard library. Builder R1 admits executable
/// vocabulary only when concrete qualification evidence justifies it.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum CoreOperation {
    Const {
        result: CoreValueId,
        value_type: ValueType,
        value: RuntimeValue,
    },
    Identity {
        result: CoreValueId,
        input: CoreValueId,
    },
    AddI64 {
        result: CoreValueId,
        left: CoreValueId,
        right: CoreValueId,
    },
    ConcatText {
        result: CoreValueId,
        left: CoreValueId,
        right: CoreValueId,
    },
    /// Appends one item to a bounded list, dropping the oldest items on overflow.
    ///
    /// `capacity` must be greater than zero. The result has the same list type as `list`.
    ListPushBoundedDropOldest {
        result: CoreValueId,
        list: CoreValueId,
        item: CoreValueId,
        capacity: u16,
    },
    StateRead {
        result: CoreValueId,
        slot: FieldName,
        value_type: ValueType,
    },
    StateWrite {
        slot: FieldName,
        value: CoreValueId,
    },
    EffectCall {
        effect: EffectRef,
        arguments: Vec<CoreValueId>,
        results: Vec<CoreEffectResult>,
    },
}

/// One linear Core block. R1 deliberately has no implicit branches or loops.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreBlock {
    operations: Vec<CoreOperation>,
}

impl CoreBlock {
    #[must_use]
    pub const fn new(operations: Vec<CoreOperation>) -> Self {
        Self { operations }
    }

    #[must_use]
    pub fn operations(&self) -> &[CoreOperation] {
        &self.operations
    }
}

/// Region container establishing the future control-flow lowering seam.
///
/// Builder R1 permits exactly one block. This avoids inventing branch/loop semantics before a
/// concrete endpoint requires them while keeping Core IR extensible without replacing the module
/// artifact shape.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreRegion {
    blocks: Vec<CoreBlock>,
}

impl CoreRegion {
    #[must_use]
    pub fn single(block: CoreBlock) -> Self {
        Self {
            blocks: vec![block],
        }
    }

    #[must_use]
    pub fn blocks(&self) -> &[CoreBlock] {
        &self.blocks
    }
}

/// Local structural error in a Core module artifact.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum CoreIrError {
    TooManyPorts,
    TooManyOperations,
    TooManyInstances,
    ExpectedSingleBlock,
    DuplicateInput {
        name: String,
    },
    DuplicateOutput {
        name: String,
    },
    DuplicateValue {
        value: CoreValueId,
    },
    UndefinedValue {
        value: CoreValueId,
    },
    TypeMismatch {
        value: CoreValueId,
        expected: ValueType,
        actual: ValueType,
    },
    UnknownOutputValue {
        output: String,
        value: CoreValueId,
    },
    NonCanonicalPortOrder,
    InvalidValueType {
        message: String,
    },
    InvalidOperation {
        message: String,
    },
    InvalidProgram {
        message: String,
    },
}

impl fmt::Display for CoreIrError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TooManyPorts => formatter.write_str("Core module contains too many ports"),
            Self::TooManyOperations => {
                formatter.write_str("Core module contains too many operations")
            }
            Self::TooManyInstances => {
                formatter.write_str("Core program contains too many instances")
            }
            Self::ExpectedSingleBlock => {
                formatter.write_str("Builder R1 Core region must contain exactly one block")
            }
            Self::DuplicateInput { name } => write!(formatter, "duplicate Core input '{name}'"),
            Self::DuplicateOutput { name } => write!(formatter, "duplicate Core output '{name}'"),
            Self::DuplicateValue { value } => write!(
                formatter,
                "Core SSA value '{value}' is defined more than once"
            ),
            Self::UndefinedValue { value } => write!(
                formatter,
                "Core SSA value '{value}' is used before definition"
            ),
            Self::TypeMismatch {
                value,
                expected,
                actual,
            } => write!(
                formatter,
                "Core SSA value '{value}' has type {actual:?}, expected {expected:?}"
            ),
            Self::UnknownOutputValue { output, value } => {
                write!(
                    formatter,
                    "Core output '{output}' references undefined value '{value}'"
                )
            }
            Self::NonCanonicalPortOrder => {
                formatter.write_str("Core input/output ports are not in canonical name order")
            }
            Self::InvalidValueType { message } => {
                write!(formatter, "invalid Core value type: {message}")
            }
            Self::InvalidOperation { message } => {
                write!(formatter, "invalid Core operation: {message}")
            }
            Self::InvalidProgram { message } => {
                write!(formatter, "invalid Core program: {message}")
            }
        }
    }
}

impl std::error::Error for CoreIrError {}

/// Immutable reusable Core implementation artifact for one module manifest.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub struct CoreModule {
    inputs: Vec<CoreInput>,
    outputs: Vec<CoreOutput>,
    region: CoreRegion,
}

impl CoreModule {
    /// Creates a canonical Core module artifact.
    ///
    /// # Errors
    /// Returns [`CoreIrError`] when SSA, type, port, or R1 region invariants fail.
    pub fn new(
        mut inputs: Vec<CoreInput>,
        mut outputs: Vec<CoreOutput>,
        region: CoreRegion,
    ) -> Result<Self, CoreIrError> {
        inputs.sort_by(|left, right| left.name.cmp(&right.name));
        outputs.sort_by(|left, right| left.name.cmp(&right.name));
        let module = Self {
            inputs,
            outputs,
            region,
        };
        module.validate()?;
        Ok(module)
    }

    #[must_use]
    pub fn inputs(&self) -> &[CoreInput] {
        &self.inputs
    }

    #[must_use]
    pub fn outputs(&self) -> &[CoreOutput] {
        &self.outputs
    }

    #[must_use]
    pub const fn region(&self) -> &CoreRegion {
        &self.region
    }

    /// Infers the SSA type table using only Core-local semantics.
    ///
    /// State/effect declarations are cross-checked against System IR by `smi-compiler`.
    ///
    /// # Errors
    /// Returns [`CoreIrError`] for invalid SSA ordering or local type mismatches.
    pub fn infer_value_types(&self) -> Result<BTreeMap<CoreValueId, ValueType>, CoreIrError> {
        if self.inputs.len() > MAX_CORE_PORTS || self.outputs.len() > MAX_CORE_PORTS {
            return Err(CoreIrError::TooManyPorts);
        }
        ensure_canonical_core_ports(&self.inputs, true)?;
        ensure_canonical_core_outputs(&self.outputs)?;
        if self.region.blocks.len() != 1 {
            return Err(CoreIrError::ExpectedSingleBlock);
        }
        let operations = &self.region.blocks[0].operations;
        if operations.len() > MAX_CORE_OPERATIONS {
            return Err(CoreIrError::TooManyOperations);
        }

        let mut types = BTreeMap::new();
        for input in &self.inputs {
            input
                .value_type
                .validate()
                .map_err(|error| CoreIrError::InvalidValueType {
                    message: error.to_string(),
                })?;
            insert_type(&mut types, input.value, input.value_type.clone())?;
        }

        for operation in operations {
            infer_operation(operation, &mut types)?;
        }

        for output in &self.outputs {
            output
                .value_type
                .validate()
                .map_err(|error| CoreIrError::InvalidValueType {
                    message: error.to_string(),
                })?;
            let Some(actual) = types.get(&output.value) else {
                return Err(CoreIrError::UnknownOutputValue {
                    output: output.name.to_string(),
                    value: output.value,
                });
            };
            if actual != &output.value_type {
                return Err(CoreIrError::TypeMismatch {
                    value: output.value,
                    expected: output.value_type.clone(),
                    actual: actual.clone(),
                });
            }
        }
        Ok(types)
    }

    /// Re-validates a Core module artifact.
    ///
    /// # Errors
    /// Returns [`CoreIrError`] for invalid local structure or SSA typing.
    pub fn validate(&self) -> Result<(), CoreIrError> {
        self.infer_value_types().map(|_| ())
    }

    /// Encodes this module into canonical immutable artifact bytes.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] when local validation or serialization fails.
    pub fn to_canonical_bytes(&self) -> Result<Vec<u8>, SystemWireError> {
        self.validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        encode_document(CORE_MODULE_DOCUMENT_KIND, CORE_MODULE_DOCUMENT_SCHEMA, self)
    }

    /// Decodes one canonical Core module artifact.
    ///
    /// # Errors
    /// Returns [`SystemWireError`] for unsupported, malformed, non-canonical, or invalid input.
    pub fn from_canonical_bytes(bytes: &[u8]) -> Result<Self, SystemWireError> {
        let value: Self = decode_document(
            CORE_MODULE_DOCUMENT_KIND,
            CORE_MODULE_DOCUMENT_SCHEMA,
            bytes,
        )?;
        value
            .validate()
            .map_err(|error| SystemWireError::InvalidCanonicalDocument(error.to_string()))?;
        ensure_canonical(
            CORE_MODULE_DOCUMENT_KIND,
            CORE_MODULE_DOCUMENT_SCHEMA,
            &value,
            bytes,
        )?;
        Ok(value)
    }
}

fn ensure_canonical_core_ports(inputs: &[CoreInput], input: bool) -> Result<(), CoreIrError> {
    let mut previous: Option<&FieldName> = None;
    let mut values = BTreeSet::new();
    for port in inputs {
        if let Some(prior) = previous {
            if prior >= &port.name {
                return if prior == &port.name {
                    Err(if input {
                        CoreIrError::DuplicateInput {
                            name: port.name.to_string(),
                        }
                    } else {
                        CoreIrError::DuplicateOutput {
                            name: port.name.to_string(),
                        }
                    })
                } else {
                    Err(CoreIrError::NonCanonicalPortOrder)
                };
            }
        }
        if !values.insert(port.value) {
            return Err(CoreIrError::DuplicateValue { value: port.value });
        }
        previous = Some(&port.name);
    }
    Ok(())
}

fn ensure_canonical_core_outputs(outputs: &[CoreOutput]) -> Result<(), CoreIrError> {
    let mut previous: Option<&FieldName> = None;
    for port in outputs {
        if let Some(prior) = previous {
            if prior >= &port.name {
                return if prior == &port.name {
                    Err(CoreIrError::DuplicateOutput {
                        name: port.name.to_string(),
                    })
                } else {
                    Err(CoreIrError::NonCanonicalPortOrder)
                };
            }
        }
        previous = Some(&port.name);
    }
    Ok(())
}

fn insert_type(
    types: &mut BTreeMap<CoreValueId, ValueType>,
    value: CoreValueId,
    value_type: ValueType,
) -> Result<(), CoreIrError> {
    if types.insert(value, value_type).is_some() {
        return Err(CoreIrError::DuplicateValue { value });
    }
    Ok(())
}

fn required_type(
    types: &BTreeMap<CoreValueId, ValueType>,
    value: CoreValueId,
) -> Result<&ValueType, CoreIrError> {
    types
        .get(&value)
        .ok_or(CoreIrError::UndefinedValue { value })
}

fn expect_type(
    types: &BTreeMap<CoreValueId, ValueType>,
    value: CoreValueId,
    expected: &ValueType,
) -> Result<(), CoreIrError> {
    let actual = required_type(types, value)?;
    if actual == expected {
        Ok(())
    } else {
        Err(CoreIrError::TypeMismatch {
            value,
            expected: expected.clone(),
            actual: actual.clone(),
        })
    }
}

fn infer_operation(
    operation: &CoreOperation,
    types: &mut BTreeMap<CoreValueId, ValueType>,
) -> Result<(), CoreIrError> {
    match operation {
        CoreOperation::Const {
            result,
            value_type,
            value,
        } => {
            value_type
                .validate()
                .map_err(|error| CoreIrError::InvalidValueType {
                    message: error.to_string(),
                })?;
            if !value.matches_type(value_type) {
                return Err(CoreIrError::InvalidValueType {
                    message: format!(
                        "constant value {value:?} does not match declared type {value_type:?}"
                    ),
                });
            }
            insert_type(types, *result, value_type.clone())
        }
        CoreOperation::Identity { result, input } => {
            let value_type = required_type(types, *input)?.clone();
            insert_type(types, *result, value_type)
        }
        CoreOperation::AddI64 {
            result,
            left,
            right,
        } => {
            expect_type(types, *left, &ValueType::I64)?;
            expect_type(types, *right, &ValueType::I64)?;
            insert_type(types, *result, ValueType::I64)
        }
        CoreOperation::ConcatText {
            result,
            left,
            right,
        } => {
            expect_type(types, *left, &ValueType::Text)?;
            expect_type(types, *right, &ValueType::Text)?;
            insert_type(types, *result, ValueType::Text)
        }
        CoreOperation::ListPushBoundedDropOldest {
            result,
            list,
            item,
            capacity,
        } => {
            if *capacity == 0 {
                return Err(CoreIrError::InvalidOperation {
                    message: "bounded list capacity must be greater than zero".to_owned(),
                });
            }
            let list_type = required_type(types, *list)?.clone();
            let ValueType::List(item_type) = &list_type else {
                return Err(CoreIrError::InvalidOperation {
                    message: format!("Core SSA value '{list}' is not a list"),
                });
            };
            expect_type(types, *item, item_type)?;
            insert_type(types, *result, list_type)
        }
        CoreOperation::StateRead {
            result, value_type, ..
        } => {
            value_type
                .validate()
                .map_err(|error| CoreIrError::InvalidValueType {
                    message: error.to_string(),
                })?;
            insert_type(types, *result, value_type.clone())
        }
        CoreOperation::StateWrite { value, .. } => {
            required_type(types, *value)?;
            Ok(())
        }
        CoreOperation::EffectCall {
            arguments, results, ..
        } => {
            for argument in arguments {
                required_type(types, *argument)?;
            }
            for result in results {
                result
                    .value_type
                    .validate()
                    .map_err(|error| CoreIrError::InvalidValueType {
                        message: error.to_string(),
                    })?;
                insert_type(types, result.value, result.value_type.clone())?;
            }
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        CoreBlock, CoreInput, CoreIrError, CoreModule, CoreOperation, CoreOutput, CoreRegion,
        CoreValueId,
    };
    use crate::core_ir::RuntimeValue;
    use crate::{FieldName, ValueType};

    #[test]
    fn core_module_enforces_ssa_and_types() {
        let input = CoreInput::new(
            FieldName::new("value").expect("input name"),
            CoreValueId::new(0),
            ValueType::I64,
        );
        let module = CoreModule::new(
            vec![input],
            vec![CoreOutput::new(
                FieldName::new("result").expect("output name"),
                CoreValueId::new(2),
                ValueType::I64,
            )],
            CoreRegion::single(CoreBlock::new(vec![
                CoreOperation::Const {
                    result: CoreValueId::new(1),
                    value_type: ValueType::I64,
                    value: RuntimeValue::I64(1),
                },
                CoreOperation::AddI64 {
                    result: CoreValueId::new(2),
                    left: CoreValueId::new(0),
                    right: CoreValueId::new(1),
                },
            ])),
        )
        .expect("valid Core module");
        assert_eq!(
            module
                .infer_value_types()
                .expect("type table")
                .get(&CoreValueId::new(2)),
            Some(&ValueType::I64)
        );
    }

    #[test]
    fn core_module_rejects_use_before_definition() {
        let error = CoreModule::new(
            Vec::new(),
            vec![CoreOutput::new(
                FieldName::new("result").expect("output name"),
                CoreValueId::new(2),
                ValueType::I64,
            )],
            CoreRegion::single(CoreBlock::new(vec![CoreOperation::AddI64 {
                result: CoreValueId::new(2),
                left: CoreValueId::new(0),
                right: CoreValueId::new(1),
            }])),
        )
        .expect_err("undefined operands must fail");
        assert_eq!(
            error,
            CoreIrError::UndefinedValue {
                value: CoreValueId::new(0)
            }
        );
    }

    #[test]
    fn bounded_list_push_requires_nonzero_capacity_and_matching_item_type() {
        let list_type = ValueType::List(Box::new(ValueType::Text));
        let valid = CoreModule::new(
            vec![
                CoreInput::new(
                    FieldName::new("item").expect("item name"),
                    CoreValueId::new(0),
                    ValueType::Text,
                ),
                CoreInput::new(
                    FieldName::new("queue").expect("queue name"),
                    CoreValueId::new(1),
                    list_type.clone(),
                ),
            ],
            vec![CoreOutput::new(
                FieldName::new("result").expect("output name"),
                CoreValueId::new(2),
                list_type.clone(),
            )],
            CoreRegion::single(CoreBlock::new(vec![
                CoreOperation::ListPushBoundedDropOldest {
                    result: CoreValueId::new(2),
                    list: CoreValueId::new(1),
                    item: CoreValueId::new(0),
                    capacity: 3,
                },
            ])),
        );
        assert!(valid.is_ok());

        let zero_capacity = CoreModule::new(
            vec![
                CoreInput::new(
                    FieldName::new("item").expect("item name"),
                    CoreValueId::new(0),
                    ValueType::Text,
                ),
                CoreInput::new(
                    FieldName::new("queue").expect("queue name"),
                    CoreValueId::new(1),
                    list_type.clone(),
                ),
            ],
            Vec::new(),
            CoreRegion::single(CoreBlock::new(vec![
                CoreOperation::ListPushBoundedDropOldest {
                    result: CoreValueId::new(2),
                    list: CoreValueId::new(1),
                    item: CoreValueId::new(0),
                    capacity: 0,
                },
            ])),
        );
        assert!(matches!(
            zero_capacity,
            Err(CoreIrError::InvalidOperation { .. })
        ));
    }

    #[test]
    fn bounded_list_push_rejects_mismatched_item_type() {
        let module = CoreModule::new(
            vec![
                CoreInput::new(
                    FieldName::new("item").expect("item name"),
                    CoreValueId::new(0),
                    ValueType::I64,
                ),
                CoreInput::new(
                    FieldName::new("queue").expect("queue name"),
                    CoreValueId::new(1),
                    ValueType::List(Box::new(ValueType::Text)),
                ),
            ],
            Vec::new(),
            CoreRegion::single(CoreBlock::new(vec![
                CoreOperation::ListPushBoundedDropOldest {
                    result: CoreValueId::new(2),
                    list: CoreValueId::new(1),
                    item: CoreValueId::new(0),
                    capacity: 3,
                },
            ])),
        );
        assert!(matches!(module, Err(CoreIrError::TypeMismatch { .. })));
    }

    #[test]
    fn core_module_schema_v1_is_not_silently_accepted_after_v2_expansion() {
        let module = CoreModule::new(
            Vec::new(),
            Vec::new(),
            CoreRegion::single(CoreBlock::new(Vec::new())),
        )
        .expect("empty Core module");
        let bytes = module.to_canonical_bytes().expect("canonical Core module");
        let mut document: serde_json::Value =
            serde_json::from_slice(&bytes).expect("Core document JSON");
        document["schema"] = serde_json::json!(1);
        let schema_one = serde_json::to_vec(&document).expect("schema-one bytes");
        assert!(matches!(
            CoreModule::from_canonical_bytes(&schema_one),
            Err(crate::system_wire::SystemWireError::UnsupportedDocumentSchema { schema: 1, .. })
        ));
    }

    #[test]
    fn runtime_values_match_structural_types_exactly() {
        assert!(RuntimeValue::Text("hello".to_owned()).matches_type(&ValueType::Text));
        assert!(!RuntimeValue::I64(1).matches_type(&ValueType::U64));
        assert_eq!(
            RuntimeValue::from_f64(-0.0).as_f64().map(f64::to_bits),
            Some((-0.0_f64).to_bits())
        );
    }
}
